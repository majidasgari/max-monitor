use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::gpu::collect_gpus;
use crate::json::escape_json_str;
use crate::metrics::read_trimmed;

#[derive(Clone, Debug)]
pub struct AboutItem {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug)]
pub struct AboutSection {
    pub tab: String,
    pub title: String,
    pub items: Vec<AboutItem>,
}

pub fn collect_about_pc() -> Vec<AboutSection> {
    vec![
        collect_os_section(),
        collect_desktop_section(),
        collect_kernel_section(),
        collect_kernel_security_section(),
        collect_board_section(),
        collect_cpu_section(),
        collect_memory_section(),
        collect_gpu_section(),
        collect_storage_section(),
        collect_network_section(),
    ]
}

fn collect_os_section() -> AboutSection {
    let mut items = Vec::new();
    let hostname = read_trimmed("/proc/sys/kernel/hostname").unwrap_or_else(|| "linux".to_string());
    items.push(AboutItem {
        label: "Hostname".to_string(),
        value: hostname,
    });

    let os_pretty = parse_os_release("PRETTY_NAME").unwrap_or_else(|| "Linux".to_string());
    let os_id = parse_os_release("ID").unwrap_or_default();
    let os_codename = parse_os_release("VERSION_CODENAME").unwrap_or_default();
    items.push(AboutItem {
        label: "Operating System".to_string(),
        value: os_pretty,
    });
    if !os_id.is_empty() || !os_codename.is_empty() {
        items.push(AboutItem {
            label: "Distribution ID / Codename".to_string(),
            value: format!("{os_id} ({os_codename})").trim().to_string(),
        });
    }

    let init_pid1 = read_trimmed("/proc/1/comm").unwrap_or_else(|| "unknown".to_string());
    let systemd_ver = Command::new("systemctl")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .map(|l| l.trim().to_string())
        })
        .unwrap_or_default();
    items.push(AboutItem {
        label: "Init System".to_string(),
        value: if systemd_ver.is_empty() {
            init_pid1
        } else {
            format!("{init_pid1} ({systemd_ver})")
        },
    });

    let boot_mode = if Path::new("/sys/firmware/efi").exists() {
        "UEFI"
    } else {
        "Legacy BIOS"
    };
    items.push(AboutItem {
        label: "Boot Mode".to_string(),
        value: boot_mode.to_string(),
    });

    let tz = read_trimmed("/etc/timezone")
        .or_else(|| std::env::var("TZ").ok())
        .unwrap_or_else(|| "System default".to_string());
    let lang = std::env::var("LANG").unwrap_or_else(|_| "C.UTF-8".to_string());
    items.push(AboutItem {
        label: "Timezone & Locale".to_string(),
        value: format!("{tz}  •  {lang}"),
    });

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "unknown".to_string());
    let user = std::env::var("USER").unwrap_or_else(|_| "unknown".to_string());
    items.push(AboutItem {
        label: "Current User & Shell".to_string(),
        value: format!("{user}  •  {shell}"),
    });

    if let Some(up) = read_trimmed("/proc/uptime")
        .and_then(|s| s.split_whitespace().next().map(|v| v.to_string()))
        .and_then(|v| v.parse::<f64>().ok())
    {
        let secs = up as u64;
        let days = secs / 86400;
        let hours = (secs % 86400) / 3600;
        let mins = (secs % 3600) / 60;
        items.push(AboutItem {
            label: "System Uptime".to_string(),
            value: format!("{days}d {hours}h {mins}m"),
        });
    }

    AboutSection {
        tab: "OS & Desktop".to_string(),
        title: "Operating System".to_string(),
        items,
    }
}

fn collect_desktop_section() -> AboutSection {
    let mut items = Vec::new();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".to_string());
    let session_desktop =
        std::env::var("XDG_SESSION_DESKTOP").unwrap_or_else(|_| "Unknown".to_string());
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "Unknown".to_string());

    items.push(AboutItem {
        label: "Desktop Environment".to_string(),
        value: format!("{desktop} (session: {session_desktop})"),
    });
    items.push(AboutItem {
        label: "Display Server".to_string(),
        value: session_type.to_uppercase(),
    });

    let wayland_disp = std::env::var("WAYLAND_DISPLAY").unwrap_or_default();
    let x11_disp = std::env::var("DISPLAY").unwrap_or_default();
    if !wayland_disp.is_empty() || !x11_disp.is_empty() {
        items.push(AboutItem {
            label: "Display Sockets".to_string(),
            value: format!(
                "Wayland: {}  •  X11/XWayland: {}",
                if wayland_disp.is_empty() { "-" } else { &wayland_disp },
                if x11_disp.is_empty() { "-" } else { &x11_disp }
            ),
        });
    }

    // Try Plasma or GNOME Shell version
    if desktop.to_uppercase().contains("KDE") {
        if let Some(v) = run_version_cmd("plasmashell", "--version") {
            items.push(AboutItem {
                label: "KDE Plasma Version".to_string(),
                value: v,
            });
        }
    } else if desktop.to_uppercase().contains("GNOME") {
        if let Some(v) = run_version_cmd("gnome-shell", "--version") {
            items.push(AboutItem {
                label: "GNOME Shell Version".to_string(),
                value: v,
            });
        }
    }

    let term = std::env::var("TERM").unwrap_or_else(|_| "-".to_string());
    let term_prog = std::env::var("TERM_PROGRAM").unwrap_or_default();
    items.push(AboutItem {
        label: "Terminal".to_string(),
        value: if term_prog.is_empty() {
            term
        } else {
            format!("{term_prog} ({term})")
        },
    });

    let mut pkgs = Vec::new();
    if Path::new("/usr/bin/dpkg").exists() {
        pkgs.push("APT/dpkg");
    }
    if Path::new("/usr/bin/flatpak").exists() {
        pkgs.push("Flatpak");
    }
    if Path::new("/usr/bin/snap").exists() {
        pkgs.push("Snap");
    }
    if !pkgs.is_empty() {
        items.push(AboutItem {
            label: "Package Formats".to_string(),
            value: pkgs.join(", "),
        });
    }

    AboutSection {
        tab: "OS & Desktop".to_string(),
        title: "Desktop Environment".to_string(),
        items,
    }
}

fn collect_kernel_section() -> AboutSection {
    let mut items = Vec::new();
    let kernel_rel = read_trimmed("/proc/sys/kernel/osrelease").unwrap_or_default();
    let kernel_ver = read_trimmed("/proc/sys/kernel/version").unwrap_or_default();
    items.push(AboutItem {
        label: "Kernel Release".to_string(),
        value: format!("{kernel_rel} ({})", std::env::consts::ARCH),
    });
    if !kernel_ver.is_empty() {
        items.push(AboutItem {
            label: "Kernel Build".to_string(),
            value: kernel_ver,
        });
    }
    if let Some(cmdline) = read_trimmed("/proc/cmdline") {
        items.push(AboutItem {
            label: "Boot Parameters".to_string(),
            value: cmdline,
        });
    }
    if let Ok(mods) = fs::read_to_string("/proc/modules") {
        items.push(AboutItem {
            label: "Loaded Modules".to_string(),
            value: format!("{} active kernel modules", mods.lines().count()),
        });
    }
    let cgroup_v2 = Path::new("/sys/fs/cgroup/cgroup.controllers").exists();
    items.push(AboutItem {
        label: "cgroups Hierarchy".to_string(),
        value: if cgroup_v2 { "cgroups v2 (unified)" } else { "cgroups v1 / hybrid" }.to_string(),
    });
    if let Some(virt) = run_version_cmd("systemd-detect-virt", "") {
        items.push(AboutItem {
            label: "Virtualization".to_string(),
            value: virt,
        });
    }

    AboutSection {
        tab: "Kernel & Security".to_string(),
        title: "Linux Kernel".to_string(),
        items,
    }
}

fn collect_kernel_security_section() -> AboutSection {
    let mut items = Vec::new();
    if let Some(lsm) = read_trimmed("/sys/kernel/security/lsm") {
        items.push(AboutItem {
            label: "Linux Security Modules".to_string(),
            value: lsm,
        });
    }
    if let Some(ent) = read_trimmed("/proc/sys/kernel/random/entropy_avail") {
        items.push(AboutItem {
            label: "Kernel Entropy".to_string(),
            value: format!("{ent} bits"),
        });
    }
    if let Ok(entries) = fs::read_dir("/sys/devices/system/cpu/vulnerabilities") {
        let mut list: Vec<(String, String)> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                let val = read_trimmed(&e.path().to_string_lossy())?;
                Some((name, val))
            })
            .collect();
        list.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, val) in list.into_iter().take(12) {
            items.push(AboutItem {
                label: format!("Mitigation: {name}"),
                value: val,
            });
        }
    }

    AboutSection {
        tab: "Kernel & Security".to_string(),
        title: "Security & CPU Mitigations".to_string(),
        items,
    }
}

fn collect_board_section() -> AboutSection {
    let mut items = Vec::new();
    let dmi = "/sys/devices/virtual/dmi/id";
    let sys_vendor = read_trimmed(&format!("{dmi}/sys_vendor")).unwrap_or_default();
    let prod_name = read_trimmed(&format!("{dmi}/product_name")).unwrap_or_default();
    let prod_ver = read_trimmed(&format!("{dmi}/product_version")).unwrap_or_default();
    if !sys_vendor.is_empty() || !prod_name.is_empty() {
        items.push(AboutItem {
            label: "Device Model".to_string(),
            value: format!("{sys_vendor} {prod_name} {prod_ver}").trim().to_string(),
        });
    }

    let board_vendor = read_trimmed(&format!("{dmi}/board_vendor")).unwrap_or_default();
    let board_name = read_trimmed(&format!("{dmi}/board_name")).unwrap_or_default();
    if !board_vendor.is_empty() || !board_name.is_empty() {
        items.push(AboutItem {
            label: "Motherboard".to_string(),
            value: format!("{board_vendor} {board_name}").trim().to_string(),
        });
    }

    let bios_vendor = read_trimmed(&format!("{dmi}/bios_vendor")).unwrap_or_default();
    let bios_ver = read_trimmed(&format!("{dmi}/bios_version")).unwrap_or_default();
    let bios_date = read_trimmed(&format!("{dmi}/bios_date")).unwrap_or_default();
    if !bios_vendor.is_empty() || !bios_ver.is_empty() {
        items.push(AboutItem {
            label: "BIOS / UEFI".to_string(),
            value: format!("{bios_vendor} {bios_ver} ({bios_date})").trim().to_string(),
        });
    }

    if items.is_empty() {
        items.push(AboutItem {
            label: "Hardware DMI".to_string(),
            value: "Unavailable (VM or restricted sysfs)".to_string(),
        });
    }

    AboutSection {
        tab: "Board & BIOS".to_string(),
        title: "System & Motherboard".to_string(),
        items,
    }
}

fn collect_cpu_section() -> AboutSection {
    let mut items = Vec::new();
    let mut model = String::new();
    let mut vendor = String::new();
    let mut logical_cores = 0usize;
    let mut physical_ids = HashSet::new();
    let mut core_ids = HashSet::new();
    let mut flags = String::new();

    if let Ok(info) = fs::read_to_string("/proc/cpuinfo") {
        let mut cur_phys = String::new();
        for line in info.lines() {
            if line.trim().is_empty() {
                cur_phys.clear();
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim();
                let val = v.trim();
                match key {
                    "processor" => logical_cores += 1,
                    "model name" if model.is_empty() => model = val.to_string(),
                    "vendor_id" if vendor.is_empty() => vendor = val.to_string(),
                    "physical id" => {
                        cur_phys = val.to_string();
                        physical_ids.insert(cur_phys.clone());
                    }
                    "core id" => {
                        core_ids.insert(format!("{cur_phys}:{val}"));
                    }
                    "flags" if flags.is_empty() => flags = val.to_string(),
                    _ => {}
                }
            }
        }
    }

    items.push(AboutItem {
        label: "Processor Model".to_string(),
        value: if model.is_empty() {
            "Unknown CPU".to_string()
        } else {
            model
        },
    });
    if !vendor.is_empty() {
        items.push(AboutItem {
            label: "Vendor".to_string(),
            value: vendor,
        });
    }
    let phys_count = if core_ids.is_empty() {
        logical_cores
    } else {
        core_ids.len()
    };
    items.push(AboutItem {
        label: "Cores / Threads".to_string(),
        value: format!("{phys_count} physical cores / {logical_cores} logical threads"),
    });

    if let Some(max_khz) = read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
        .and_then(|s| s.parse::<f64>().ok())
    {
        items.push(AboutItem {
            label: "Max Boost Frequency".to_string(),
            value: format!("{:.2} GHz", max_khz / 1_000_000.0),
        });
    }

    let mut caches = Vec::new();
    for idx in 0..=4 {
        let base = format!("/sys/devices/system/cpu/cpu0/cache/index{idx}");
        if let (Some(lvl), Some(ctype), Some(sz)) = (
            read_trimmed(&format!("{base}/level")),
            read_trimmed(&format!("{base}/type")),
            read_trimmed(&format!("{base}/size")),
        ) {
            caches.push(format!("L{lvl} ({ctype}): {sz}"));
        }
    }
    if !caches.is_empty() {
        items.push(AboutItem {
            label: "Cache Hierarchy".to_string(),
            value: caches.join("  •  "),
        });
    }

    let flag_set: HashSet<&str> = flags.split_whitespace().collect();
    let highlights: Vec<&str> = ["avx2", "avx512f", "aes", "vmx", "svm", "sha_ni"]
        .into_iter()
        .filter(|f| flag_set.contains(f))
        .collect();
    if !highlights.is_empty() {
        items.push(AboutItem {
            label: "Key Extensions".to_string(),
            value: highlights.join(", ").to_uppercase(),
        });
    }

    AboutSection {
        tab: "CPU & Memory".to_string(),
        title: "Processor (CPU)".to_string(),
        items,
    }
}

fn collect_memory_section() -> AboutSection {
    let mut items = Vec::new();
    let mut total_kb = 0u64;
    let mut swap_kb = 0u64;
    if let Ok(mem) = fs::read_to_string("/proc/meminfo") {
        for line in mem.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let kb: u64 = v
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                match k.trim() {
                    "MemTotal" => total_kb = kb,
                    "SwapTotal" => swap_kb = kb,
                    _ => {}
                }
            }
        }
    }
    items.push(AboutItem {
        label: "Total Physical RAM".to_string(),
        value: format!("{:.2} GiB ({} MiB)", total_kb as f64 / (1024.0 * 1024.0), total_kb / 1024),
    });
    items.push(AboutItem {
        label: "Swap Capacity".to_string(),
        value: format!("{:.2} GiB", swap_kb as f64 / (1024.0 * 1024.0)),
    });
    AboutSection {
        tab: "CPU & Memory".to_string(),
        title: "Memory (RAM)".to_string(),
        items,
    }
}

fn collect_gpu_section() -> AboutSection {
    let mut items = Vec::new();
    let gpus = collect_gpus();
    for (i, g) in gpus.iter().enumerate() {
        let vram = if g.vram_total_mb > 0.0 {
            format!(" • {:.0} MiB VRAM", g.vram_total_mb)
        } else {
            String::new()
        };
        items.push(AboutItem {
            label: format!("GPU #{}", i + 1),
            value: format!("{} ({}){vram}", g.name, g.vendor),
        });
    }

    if let Ok(out) = Command::new("lspci").output() {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            for line in txt.lines() {
                if line.contains("VGA compatible controller") || line.contains("3D controller") {
                    items.push(AboutItem {
                        label: "PCIe Display".to_string(),
                        value: line.to_string(),
                    });
                }
            }
        }
    }

    if items.is_empty() {
        items.push(AboutItem {
            label: "GPU".to_string(),
            value: "No GPU adapter detected".to_string(),
        });
    }

    AboutSection {
        tab: "GPU & Storage".to_string(),
        title: "Graphics (GPU)".to_string(),
        items,
    }
}

fn collect_storage_section() -> AboutSection {
    let mut items = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/block") {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| !n.starts_with("loop") && !n.starts_with("ram") && !n.starts_with("dm-"))
            .collect();
        names.sort();
        for dev in names {
            let base = format!("/sys/block/{dev}");
            let sectors = read_trimmed(&format!("{base}/size"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            if sectors == 0 {
                continue;
            }
            let gb = (sectors as f64 * 512.0) / 1_000_000_000.0;
            let model = read_trimmed(&format!("{base}/device/model"))
                .unwrap_or_else(|| "Block Device".to_string());
            let rotational = read_trimmed(&format!("{base}/queue/rotational"))
                .map(|r| if r == "0" { "SSD / NVMe" } else { "HDD" })
                .unwrap_or("Disk");
            items.push(AboutItem {
                label: dev,
                value: format!("{model} • {gb:.1} GB ({rotational})"),
            });
        }
    }
    AboutSection {
        tab: "GPU & Storage".to_string(),
        title: "Storage Devices".to_string(),
        items,
    }
}

fn collect_network_section() -> AboutSection {
    let mut items = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/net") {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n != "lo")
            .collect();
        names.sort();
        for iface in names {
            let base = format!("/sys/class/net/{iface}");
            let mac = read_trimmed(&format!("{base}/address")).unwrap_or_else(|| "-".to_string());
            let state = read_trimmed(&format!("{base}/operstate")).unwrap_or_else(|| "unknown".to_string());
            let speed = read_trimmed(&format!("{base}/speed"))
                .and_then(|s| s.parse::<i64>().ok())
                .filter(|&sp| sp > 0)
                .map(|sp| format!(" • {sp} Mbps"))
                .unwrap_or_default();
            let kind = if Path::new(&format!("{base}/wireless")).exists() {
                "Wi-Fi"
            } else {
                "Ethernet/Virtual"
            };
            items.push(AboutItem {
                label: format!("{iface} ({kind})"),
                value: format!("State: {state} • MAC: {mac}{speed}"),
            });
        }
    }
    AboutSection {
        tab: "Network".to_string(),
        title: "Network Adapters".to_string(),
        items,
    }
}

fn run_version_cmd(bin: &str, arg: &str) -> Option<String> {
    let mut cmd = Command::new(bin);
    if !arg.is_empty() {
        cmd.arg(arg);
    }
    let out = cmd.output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if txt.is_empty() {
        None
    } else {
        Some(txt.lines().next().unwrap_or("").to_string())
    }
}

fn parse_os_release(key: &str) -> Option<String> {
    let content = fs::read_to_string("/etc/os-release").ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(&format!("{key}=")) {
            return Some(rest.trim_matches('"').to_string());
        }
    }
    None
}

pub fn about_pc_to_json(sections: &[AboutSection]) -> String {
    let sec_strs: Vec<String> = sections
        .iter()
        .map(|s| {
            let item_strs: Vec<String> = s
                .items
                .iter()
                .map(|it| {
                    format!(
                        "{{\"label\":{},\"value\":{}}}",
                        escape_json_str(&it.label),
                        escape_json_str(&it.value)
                    )
                })
                .collect();
            format!(
                "{{\"tab\":{},\"title\":{},\"items\":[{}]}}",
                escape_json_str(&s.tab),
                escape_json_str(&s.title),
                item_strs.join(",")
            )
        })
        .collect();
    format!("[{}]", sec_strs.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_about_pc_sections() {
        let sections = collect_about_pc();
        assert!(sections.len() >= 8);
        assert_eq!(sections[0].tab, "OS & Desktop");
        assert_eq!(sections[0].title, "Operating System");
    }
}
