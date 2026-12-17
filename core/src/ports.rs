use std::collections::HashMap;
use std::fs;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::Path;

use crate::json::escape_json_str;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenPort {
    pub protocol: String, // "TCP", "TCP6", "UDP", "UDP6"
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: String,
    pub inode: u64,
    pub pid: i32, // -1 if unknown/permission-restricted
    pub process_name: String,
    pub cmdline: String,
    pub cwd: String,
}

#[derive(Clone, Debug)]
struct ProcSocketMeta {
    pid: i32,
    name: String,
    cmdline: String,
    cwd: String,
}

pub fn collect_open_ports() -> Vec<OpenPort> {
    let inode_map = build_socket_inode_map();
    let mut ports = Vec::new();

    let tables = [
        ("/proc/net/tcp", "TCP", false),
        ("/proc/net/tcp6", "TCP6", true),
        ("/proc/net/udp", "UDP", false),
        ("/proc/net/udp6", "UDP6", true),
    ];

    for (path, proto, is_v6) in tables {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        for line in content.lines().skip(1) {
            if let Some(entry) = parse_proc_net_line(line, proto, is_v6, &inode_map) {
                ports.push(entry);
            }
        }
    }

    // Sort: LISTEN first, then by port ascending
    ports.sort_by(|a, b| {
        let a_listen = a.state == "LISTEN";
        let b_listen = b.state == "LISTEN";
        b_listen
            .cmp(&a_listen)
            .then_with(|| a.local_port.cmp(&b.local_port))
            .then_with(|| a.protocol.cmp(&b.protocol))
    });
    ports
}

pub fn collect_ports_for_pid(pid: i32) -> Vec<OpenPort> {
    if pid <= 0 {
        return Vec::new();
    }
    let mut pid_inodes = std::collections::HashSet::new();
    let fd_dir = Path::new("/proc").join(pid.to_string()).join("fd");
    if let Ok(entries) = fs::read_dir(fd_dir) {
        for entry in entries.flatten() {
            if let Ok(target) = fs::read_link(entry.path()) {
                if let Some(inode) = parse_socket_inode(&target.to_string_lossy()) {
                    pid_inodes.insert(inode);
                }
            }
        }
    }
    if pid_inodes.is_empty() {
        return Vec::new();
    }

    let proc_name = fs::read_to_string(format!("/proc/{pid}/comm"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let cmdline = read_proc_cmdline(&Path::new("/proc").join(pid.to_string()), &proc_name);
    let cwd = read_proc_cwd(&Path::new("/proc").join(pid.to_string()));
    let mut single_map = HashMap::new();
    for inode in &pid_inodes {
        single_map.insert(
            *inode,
            ProcSocketMeta {
                pid,
                name: proc_name.clone(),
                cmdline: cmdline.clone(),
                cwd: cwd.clone(),
            },
        );
    }

    let mut out = Vec::new();
    for (path, proto, is_v6) in [
        ("/proc/net/tcp", "TCP", false),
        ("/proc/net/tcp6", "TCP6", true),
        ("/proc/net/udp", "UDP", false),
        ("/proc/net/udp6", "UDP6", true),
    ] {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        for line in content.lines().skip(1) {
            if let Some(entry) = parse_proc_net_line(line, proto, is_v6, &single_map) {
                if entry.pid == pid {
                    out.push(entry);
                }
            }
        }
    }
    out.sort_by_key(|p| p.local_port);
    out
}

fn build_socket_inode_map() -> HashMap<u64, ProcSocketMeta> {
    let mut map = HashMap::new();
    let Ok(proc_entries) = fs::read_dir("/proc") else {
        return map;
    };
    for entry in proc_entries.flatten() {
        let fname = entry.file_name();
        let Some(pid_str) = fname.to_str() else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<i32>() else {
            continue;
        };
        let fd_dir = entry.path().join("fd");
        let Ok(fds) = fs::read_dir(&fd_dir) else {
            continue;
        };
        let mut meta: Option<ProcSocketMeta> = None;
        for fd in fds.flatten() {
            let Ok(target) = fs::read_link(fd.path()) else {
                continue;
            };
            if let Some(inode) = parse_socket_inode(&target.to_string_lossy()) {
                let m = meta.get_or_insert_with(|| {
                    let p = entry.path();
                    let name = fs::read_to_string(p.join("comm"))
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    let cmdline = read_proc_cmdline(&p, &name);
                    let cwd = read_proc_cwd(&p);
                    ProcSocketMeta {
                        pid,
                        name,
                        cmdline,
                        cwd,
                    }
                });
                map.insert(inode, m.clone());
            }
        }
    }
    map
}

fn read_proc_cmdline(proc_path: &Path, fallback: &str) -> String {
    let Ok(bytes) = fs::read(proc_path.join("cmdline")) else {
        return fallback.to_string();
    };
    let parts: Vec<String> = bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).to_string())
        .collect();
    if parts.is_empty() {
        fallback.to_string()
    } else {
        parts.join(" ")
    }
}

fn read_proc_cwd(proc_path: &Path) -> String {
    fs::read_link(proc_path.join("cwd"))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn parse_socket_inode(link_target: &str) -> Option<u64> {
    let inner = link_target
        .strip_prefix("socket:[")?
        .strip_suffix(']')?;
    inner.parse::<u64>().ok()
}

fn parse_proc_net_line(
    line: &str,
    proto: &str,
    is_v6: bool,
    inode_map: &HashMap<u64, ProcSocketMeta>,
) -> Option<OpenPort> {
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() < 10 {
        return None;
    }
    let (local_addr, local_port) = parse_hex_addr_port(cols[1], is_v6)?;
    let (remote_addr, remote_port) = parse_hex_addr_port(cols[2], is_v6)?;
    let state = decode_tcp_state(cols[3], proto.starts_with("UDP"));
    let inode: u64 = cols[9].parse().ok()?;
    if inode == 0 {
        return None;
    }
    let (pid, process_name, cmdline, cwd) = inode_map
        .get(&inode)
        .map(|m| (m.pid, m.name.clone(), m.cmdline.clone(), m.cwd.clone()))
        .unwrap_or((-1, String::new(), String::new(), String::new()));

    Some(OpenPort {
        protocol: proto.to_string(),
        local_addr,
        local_port,
        remote_addr,
        remote_port,
        state,
        inode,
        pid,
        process_name,
        cmdline,
        cwd,
    })
}

pub fn parse_hex_addr_port(token: &str, is_v6: bool) -> Option<(String, u16)> {
    let (hex_ip, hex_port) = token.split_once(':')?;
    let port = u16::from_str_radix(hex_port, 16).ok()?;
    let addr = if !is_v6 {
        let raw = u32::from_str_radix(hex_ip, 16).ok()?;
        let ip = Ipv4Addr::from(u32::from_be(raw.to_be()).swap_bytes());
        ip.to_string()
    } else {
        if hex_ip.len() != 32 {
            return None;
        }
        let mut bytes = [0u8; 16];
        for i in 0..4 {
            let chunk = &hex_ip[i * 8..(i + 1) * 8];
            let word = u32::from_str_radix(chunk, 16).ok()?;
            let le_bytes = word.to_le_bytes();
            bytes[i * 4..i * 4 + 4].copy_from_slice(&le_bytes);
        }
        Ipv6Addr::from(bytes).to_string()
    };
    Some((addr, port))
}

fn decode_tcp_state(hex: &str, is_udp: bool) -> String {
    match hex {
        "01" => "ESTABLISHED",
        "02" => "SYN_SENT",
        "03" => "SYN_RECV",
        "04" => "FIN_WAIT1",
        "05" => "FIN_WAIT2",
        "06" => "TIME_WAIT",
        "07" => if is_udp { "UNCONN" } else { "CLOSE" },
        "08" => "CLOSE_WAIT",
        "09" => "LAST_ACK",
        "0A" => "LISTEN",
        "0B" => "CLOSING",
        _ => "UNKNOWN",
    }
    .to_string()
}

pub fn ports_to_json(ports: &[OpenPort]) -> String {
    let items: Vec<String> = ports
        .iter()
        .map(|p| {
            format!(
                "{{\"protocol\":{},\"local_addr\":{},\"local_port\":{},\"remote_addr\":{},\"remote_port\":{},\"state\":{},\"inode\":{},\"pid\":{},\"process_name\":{},\"cmdline\":{},\"cwd\":{}}}",
                escape_json_str(&p.protocol),
                escape_json_str(&p.local_addr),
                p.local_port,
                escape_json_str(&p.remote_addr),
                p.remote_port,
                escape_json_str(&p.state),
                p.inode,
                p.pid,
                escape_json_str(&p.process_name),
                escape_json_str(&p.cmdline),
                escape_json_str(&p.cwd)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipv4_hex_addr_and_port() {
        // 0100007F:1F90 -> 127.0.0.1:8080 (on little-endian Linux /proc/net/tcp)
        let (addr, port) = parse_hex_addr_port("0100007F:1F90", false).unwrap();
        assert_eq!(addr, "127.0.0.1");
        assert_eq!(port, 8080);
    }

    #[test]
    fn parses_ipv6_loopback_hex_addr() {
        let (addr, port) =
            parse_hex_addr_port("00000000000000000000000001000000:0035", true).unwrap();
        assert_eq!(addr, "::1");
        assert_eq!(port, 53);
    }

    #[test]
    fn parses_socket_inode_link() {
        assert_eq!(parse_socket_inode("socket:[123456]"), Some(123456));
        assert_eq!(parse_socket_inode("/dev/null"), None);
    }
}
