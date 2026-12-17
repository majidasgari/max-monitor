use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use crate::json::{escape_json_str, fmt_f64};
use crate::ports::{collect_ports_for_pid, ports_to_json, OpenPort};
use crate::sys_libc::{
    clock_ticks_per_sec, current_uid, page_size_bytes, send_signal, set_process_affinity,
    set_process_nice, SIGCONT, SIGKILL, SIGSTOP, SIGTERM,
};

#[derive(Clone, Debug, Default)]
pub struct ProcessInfo {
    pub pid: i32,
    pub ppid: i32,
    pub name: String,
    pub app_group: String,
    pub runtime_badge: String, // "Native", "Flatpak", "Snap", "AppImage", "Wine/Proton"
    pub state: String,
    pub uid: u32,
    pub cpu_pct: f64,
    pub rss_bytes: u64,
    pub pss_bytes: u64,
    pub threads: u32,
    pub nice: i32,
    pub cmdline: String,
}

#[derive(Clone, Debug, Default)]
pub struct ProcessDetail {
    pub pid: i32,
    pub name: String,
    pub cmdline: String,
    pub exe: String,
    pub cwd: String,
    pub cgroup: String,
    pub open_files: Vec<String>,
    pub env_keys: Vec<String>,
    pub open_ports: Vec<OpenPort>,
    pub pss_bytes: u64,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
}

pub struct ProcessCollector {
    prev_ticks: HashMap<i32, u64>,
    prev_time: Option<Instant>,
    uid_cache: HashMap<u32, String>,
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessCollector {
    pub fn new() -> Self {
        Self {
            prev_ticks: HashMap::new(),
            prev_time: None,
            uid_cache: load_passwd_uids(),
        }
    }

    pub fn username(&self, uid: u32) -> String {
        self.uid_cache
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| uid.to_string())
    }

    pub fn poll(&mut self) -> Vec<ProcessInfo> {
        let now = Instant::now();
        let dt = self
            .prev_time
            .map(|t| now.duration_since(t).as_secs_f64().max(0.05))
            .unwrap_or(1.0);
        self.prev_time = Some(now);

        let clk_tck = clock_ticks_per_sec() as f64;
        let page_sz = page_size_bytes();
        let mut next_ticks = HashMap::new();
        let mut list = Vec::new();

        let Ok(entries) = fs::read_dir("/proc") else {
            return list;
        };

        for entry in entries.flatten() {
            let fname = entry.file_name();
            let Some(pid_str) = fname.to_str() else {
                continue;
            };
            let Ok(pid) = pid_str.parse::<i32>() else {
                continue;
            };
            let proc_dir = entry.path();
            let Ok(stat_str) = fs::read_to_string(proc_dir.join("stat")) else {
                continue;
            };
            let Some((comm, rest)) = parse_stat_comm(&stat_str) else {
                continue;
            };
            let fields: Vec<&str> = rest.split_whitespace().collect();
            if fields.len() < 22 {
                continue;
            }
            let state = fields[0].to_string();
            let ppid: i32 = fields[1].parse().unwrap_or(0);
            let utime: u64 = fields[11].parse().unwrap_or(0);
            let stime: u64 = fields[12].parse().unwrap_or(0);
            let nice: i32 = fields[16].parse().unwrap_or(0);
            let threads: u32 = fields[17].parse().unwrap_or(1);
            let rss_pages: u64 = fields[21].parse().unwrap_or(0);
            let rss_bytes = rss_pages.saturating_mul(page_sz);

            let total_ticks = utime.saturating_add(stime);
            let cpu_pct = if let Some(&prev) = self.prev_ticks.get(&pid) {
                let delta = total_ticks.saturating_sub(prev) as f64;
                ((delta / clk_tck) / dt * 100.0).clamp(0.0, 10000.0)
            } else {
                0.0
            };
            next_ticks.insert(pid, total_ticks);

            let uid = read_status_uid(&proc_dir.join("status")).unwrap_or(0);
            let cmdline = read_cmdline(&proc_dir.join("cmdline"), &comm);
            let cgroup = fs::read_to_string(proc_dir.join("cgroup")).unwrap_or_default();
            let runtime_badge = detect_runtime_badge(&cmdline, &cgroup);
            let app_group = normalize_app_group(&comm, &cmdline);

            list.push(ProcessInfo {
                pid,
                ppid,
                name: comm,
                app_group,
                runtime_badge,
                state,
                uid,
                cpu_pct,
                rss_bytes,
                pss_bytes: rss_bytes,
                threads,
                nice,
                cmdline,
            });
        }

        self.prev_ticks = next_ticks;
        list.sort_by(|a, b| {
            b.cpu_pct
                .partial_cmp(&a.cpu_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.rss_bytes.cmp(&a.rss_bytes))
        });
        list
    }
}

pub fn inspect_process(pid: i32) -> Result<ProcessDetail, String> {
    if pid <= 0 {
        return Err("Invalid PID".to_string());
    }
    let base = Path::new("/proc").join(pid.to_string());
    if !base.exists() {
        return Err(format!("Process {pid} no longer exists"));
    }
    let name = fs::read_to_string(base.join("comm"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let cmdline = read_cmdline(&base.join("cmdline"), &name);
    let exe = fs::read_link(base.join("exe"))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "N/A (permission restricted)".to_string());
    let cwd = fs::read_link(base.join("cwd"))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "N/A".to_string());
    let cgroup = fs::read_to_string(base.join("cgroup"))
        .unwrap_or_default()
        .trim()
        .to_string();

    let mut open_files = Vec::new();
    if let Ok(fds) = fs::read_dir(base.join("fd")) {
        for fd in fds.flatten().take(64) {
            if let Ok(target) = fs::read_link(fd.path()) {
                open_files.push(target.to_string_lossy().to_string());
            }
        }
    }

    // Only expose env variable *keys* (never raw secret values)
    let mut env_keys = Vec::new();
    if let Ok(raw_env) = fs::read(base.join("environ")) {
        for entry in raw_env.split(|&b| b == 0).take(64) {
            if let Ok(s) = std::str::from_utf8(entry) {
                if let Some((k, _)) = s.split_once('=') {
                    if !k.is_empty() {
                        env_keys.push(k.to_string());
                    }
                }
            }
        }
    }

    let open_ports = collect_ports_for_pid(pid);
    let pss_bytes = read_pss_bytes(&base.join("smaps_rollup")).unwrap_or(0);
    let (io_read_bytes, io_write_bytes) = read_proc_io(&base.join("io"));

    Ok(ProcessDetail {
        pid,
        name,
        cmdline,
        exe,
        cwd,
        cgroup,
        open_files,
        env_keys,
        open_ports,
        pss_bytes,
        io_read_bytes,
        io_write_bytes,
    })
}

pub fn perform_process_action(pid: i32, action: &str) -> Result<(), String> {
    let sig = match action {
        "terminate" => SIGTERM,
        "kill" => SIGKILL,
        "freeze" => SIGSTOP,
        "resume" => SIGCONT,
        _ => return Err(format!("Unknown process action: {action}")),
    };
    send_signal(pid, sig)
}

pub fn apply_nice(pid: i32, nice: i32) -> Result<(), String> {
    set_process_nice(pid, nice)
}

pub fn apply_affinity(pid: i32, cores_csv: &str) -> Result<(), String> {
    let cores: Vec<usize> = cores_csv
        .split(',')
        .filter_map(|s| s.trim().parse::<usize>().ok())
        .collect();
    set_process_affinity(pid, &cores)
}

pub fn apply_cgroup_limit(pid: i32, memory_max_mb: u64, cpu_max_pct: u32) -> Result<(), String> {
    if pid <= 1 {
        return Err("Refusing to limit PID <= 1".to_string());
    }
    let cgroup_raw = fs::read_to_string(format!("/proc/{pid}/cgroup"))
        .map_err(|e| format!("Cannot read cgroup for PID {pid}: {e}"))?;
    let unit_name = cgroup_raw
        .lines()
        .find_map(|l| l.split(':').nth(2))
        .and_then(|p| p.rsplit('/').next())
        .filter(|u| u.ends_with(".scope") || u.ends_with(".service"))
        .ok_or_else(|| "Process is not in a controllable systemd user unit".to_string())?;

    let mut args = vec!["--user", "set-property", unit_name];
    let mem_prop;
    if memory_max_mb > 0 {
        mem_prop = format!("MemoryMax={memory_max_mb}M");
        args.push(&mem_prop);
    } else {
        args.push("MemoryMax=infinity");
    }
    let cpu_prop;
    if cpu_max_pct > 0 {
        cpu_prop = format!("CPUQuota={cpu_max_pct}%");
        args.push(&cpu_prop);
    } else {
        args.push("CPUQuota=infinity");
    }

    let out = Command::new("systemctl")
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to run systemctl: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn parse_stat_comm(stat: &str) -> Option<(String, &str)> {
    let lparen = stat.find('(')?;
    let rparen = stat.rfind(')')?;
    if rparen <= lparen {
        return None;
    }
    let comm = stat[lparen + 1..rparen].to_string();
    let rest = stat.get(rparen + 2..)?;
    Some((comm, rest))
}

fn read_status_uid(path: &Path) -> Option<u32> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().next()?.parse().ok();
        }
    }
    None
}

fn read_proc_io(path: &Path) -> (u64, u64) {
    let Ok(content) = fs::read_to_string(path) else {
        return (0, 0);
    };
    let mut r = 0u64;
    let mut w = 0u64;
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("read_bytes:") {
            r = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("write_bytes:") {
            w = v.trim().parse().unwrap_or(0);
        }
    }
    (r, w)
}

fn read_pss_bytes(path: &Path) -> Option<u64> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("Pss:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb * 1024);
        }
    }
    None
}

fn read_cmdline(path: &Path, fallback: &str) -> String {
    let Ok(bytes) = fs::read(path) else {
        return fallback.to_string();
    };
    if bytes.is_empty() {
        return format!("[{fallback}]");
    }
    let parts: Vec<String> = bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).to_string())
        .collect();
    if parts.is_empty() {
        format!("[{fallback}]")
    } else {
        parts.join(" ")
    }
}

pub fn detect_runtime_badge(cmdline: &str, cgroup: &str) -> String {
    let lower_cmd = cmdline.to_lowercase();
    let lower_cg = cgroup.to_lowercase();
    if lower_cg.contains("app-flatpak-") || lower_cmd.contains("/app/bin/") {
        "Flatpak".to_string()
    } else if lower_cg.contains("snap.") || lower_cmd.contains("/snap/") {
        "Snap".to_string()
    } else if lower_cmd.contains(".appimage") || lower_cmd.contains("/tmp/.mount_") {
        "AppImage".to_string()
    } else if lower_cmd.contains("wine")
        || lower_cmd.contains("proton")
        || lower_cmd.ends_with(".exe")
        || lower_cmd.contains(".exe ")
    {
        "Wine/Proton".to_string()
    } else {
        "Native".to_string()
    }
}

fn normalize_app_group(comm: &str, cmdline: &str) -> String {
    let lower = comm.to_lowercase();
    if lower.contains("firefox") || lower == "web content" || lower == "isolated web co" {
        "Firefox".to_string()
    } else if lower.contains("chrome") || lower.contains("chromium") {
        "Chromium / Chrome".to_string()
    } else if lower.contains("code") && cmdline.contains("vscode") {
        "VS Code".to_string()
    } else if lower.contains("electron") {
        "Electron App".to_string()
    } else {
        comm.to_string()
    }
}

fn load_passwd_uids() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    map.insert(0, "root".to_string());
    let uid = current_uid();
    if let Ok(user) = std::env::var("USER") {
        map.insert(uid, user);
    }
    if let Ok(content) = fs::read_to_string("/etc/passwd") {
        for line in content.lines() {
            let cols: Vec<&str> = line.split(':').collect();
            if cols.len() >= 3 {
                if let Ok(u) = cols[2].parse::<u32>() {
                    map.insert(u, cols[0].to_string());
                }
            }
        }
    }
    map
}

pub fn processes_to_json(procs: &[ProcessInfo], collector: &ProcessCollector) -> String {
    let items: Vec<String> = procs
        .iter()
        .map(|p| {
            format!(
                "{{\"pid\":{},\"ppid\":{},\"name\":{},\"app_group\":{},\"runtime_badge\":{},\"state\":{},\"user\":{},\"cpu_pct\":{},\"rss_bytes\":{},\"pss_bytes\":{},\"threads\":{},\"nice\":{},\"cmdline\":{}}}",
                p.pid,
                p.ppid,
                escape_json_str(&p.name),
                escape_json_str(&p.app_group),
                escape_json_str(&p.runtime_badge),
                escape_json_str(&p.state),
                escape_json_str(&collector.username(p.uid)),
                fmt_f64(p.cpu_pct),
                p.rss_bytes,
                p.pss_bytes,
                p.threads,
                p.nice,
                escape_json_str(&p.cmdline)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn detail_to_json(d: &ProcessDetail) -> String {
    let files: Vec<String> = d.open_files.iter().map(|f| escape_json_str(f)).collect();
    let envs: Vec<String> = d.env_keys.iter().map(|k| escape_json_str(k)).collect();
    format!(
        "{{\"pid\":{},\"name\":{},\"cmdline\":{},\"exe\":{},\"cwd\":{},\"cgroup\":{},\"open_files\":[{}],\"env_keys\":[{}],\"open_ports\":{},\"pss_bytes\":{},\"io_read_bytes\":{},\"io_write_bytes\":{}}}",
        d.pid,
        escape_json_str(&d.name),
        escape_json_str(&d.cmdline),
        escape_json_str(&d.exe),
        escape_json_str(&d.cwd),
        escape_json_str(&d.cgroup),
        files.join(","),
        envs.join(","),
        ports_to_json(&d.open_ports),
        d.pss_bytes,
        d.io_read_bytes,
        d.io_write_bytes
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stat_with_spaces_in_comm() {
        let sample = "1234 (Web Content) S 100 100 100 0 -1 4194304 10 0 0 0 12 3 0 0 20 0 4 0 1000 500000 256";
        let (comm, rest) = parse_stat_comm(sample).unwrap();
        assert_eq!(comm, "Web Content");
        assert!(rest.starts_with("S 100"));
    }

    #[test]
    fn detects_runtime_badges() {
        assert_eq!(
            detect_runtime_badge("/app/bin/obs", "0::/user.slice/app-flatpak-obs.scope"),
            "Flatpak"
        );
        assert_eq!(
            detect_runtime_badge("/snap/firefox/1/firefox", "0::/user.slice"),
            "Snap"
        );
        assert_eq!(
            detect_runtime_badge("/home/max/Obsidian.AppImage", "0::/user.slice"),
            "AppImage"
        );
        assert_eq!(
            detect_runtime_badge("C:\\game.exe", "0::/user.slice"),
            "Wine/Proton"
        );
    }

    #[test]
    fn refuses_signal_on_pid_1() {
        assert!(perform_process_action(1, "terminate").is_err());
        assert!(perform_process_action(0, "kill").is_err());
    }
}
