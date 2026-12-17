use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::json::{escape_json_str, fmt_f64};
use crate::process::ProcessInfo;

#[derive(Clone, Debug)]
pub struct DesktopEntryMeta {
    pub name: String,
    pub icon: String,
}

static DESKTOP_INDEX: OnceLock<HashMap<String, DesktopEntryMeta>> = OnceLock::new();

fn desktop_index() -> &'static HashMap<String, DesktopEntryMeta> {
    DESKTOP_INDEX.get_or_init(build_desktop_index)
}

fn build_desktop_index() -> HashMap<String, DesktopEntryMeta> {
    let mut map = HashMap::new();
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/snapd/desktop/applications"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join(".local/share/applications"));
        dirs.push(PathBuf::from(&home).join(".local/share/flatpak/exports/share/applications"));
    }

    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            let mut in_main = false;
            let mut name = String::new();
            let mut icon = String::new();
            let mut exec = String::new();
            let mut no_display = false;
            for line in content.lines() {
                let t = line.trim();
                if t.starts_with('[') {
                    in_main = t == "[Desktop Entry]";
                    continue;
                }
                if !in_main {
                    continue;
                }
                if let Some(v) = t.strip_prefix("Name=") {
                    if name.is_empty() {
                        name = v.trim().to_string();
                    }
                } else if let Some(v) = t.strip_prefix("Icon=") {
                    icon = v.trim().to_string();
                } else if let Some(v) = t.strip_prefix("Exec=") {
                    exec = v.trim().to_string();
                } else if let Some(v) = t.strip_prefix("NoDisplay=") {
                    no_display = v.trim().eq_ignore_ascii_case("true");
                }
            }
            if no_display || name.is_empty() {
                continue;
            }
            let meta = DesktopEntryMeta {
                name: name.clone(),
                icon,
            };
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                map.entry(stem.to_lowercase()).or_insert_with(|| meta.clone());
            }
            if let Some(bin) = exec_basename(&exec) {
                map.entry(bin.to_lowercase()).or_insert_with(|| meta.clone());
            }
        }
    }
    map
}

pub fn exec_basename(exec: &str) -> Option<String> {
    let mut parts = exec.split_whitespace();
    let first = parts.next()?;
    let target = if first == "env" {
        parts.find(|p| !p.contains('='))?
    } else {
        first
    };
    let clean = target.trim_matches('"');
    clean
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty() && !s.starts_with('%'))
        .map(|s| s.to_string())
}

#[derive(Clone, Debug)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub runtime_badge: String,
    pub cpu_pct: f64,
    pub rss_bytes: u64,
    pub threads: u32,
    pub pids: Vec<i32>,
}

pub fn group_applications(procs: &[ProcessInfo]) -> Vec<DesktopApp> {
    let idx = desktop_index();
    let mut groups: HashMap<String, DesktopApp> = HashMap::new();

    for p in procs {
        // Skip kernel threads (PPID 2 or PID 2)
        if p.pid == 2 || p.ppid == 2 {
            continue;
        }
        let key_norm = p.app_group.to_lowercase();
        let comm_norm = p.name.to_lowercase();
        let meta = idx
            .get(&key_norm)
            .or_else(|| idx.get(&comm_norm))
            .or_else(|| {
                p.cmdline
                    .split_whitespace()
                    .next()
                    .and_then(|b| b.rsplit('/').next())
                    .and_then(|b| idx.get(&b.to_lowercase()))
            });

        let (app_name, icon) = if let Some(m) = meta {
            (m.name.clone(), m.icon.clone())
        } else {
            (p.app_group.clone(), comm_norm.clone())
        };

        let entry = groups.entry(app_name.clone()).or_insert_with(|| DesktopApp {
            id: app_name.clone(),
            name: app_name,
            icon,
            runtime_badge: p.runtime_badge.clone(),
            cpu_pct: 0.0,
            rss_bytes: 0,
            threads: 0,
            pids: Vec::new(),
        });
        entry.cpu_pct += p.cpu_pct;
        entry.rss_bytes = entry.rss_bytes.saturating_add(p.rss_bytes);
        entry.threads = entry.threads.saturating_add(p.threads);
        entry.pids.push(p.pid);
        if entry.runtime_badge == "Native" && p.runtime_badge != "Native" {
            entry.runtime_badge = p.runtime_badge.clone();
        }
    }

    let mut list: Vec<DesktopApp> = groups.into_values().collect();
    list.sort_by(|a, b| {
        b.cpu_pct
            .partial_cmp(&a.cpu_pct)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.rss_bytes.cmp(&a.rss_bytes))
    });
    list
}

pub fn applications_to_json(apps: &[DesktopApp]) -> String {
    let items: Vec<String> = apps
        .iter()
        .map(|a| {
            let pids_str: Vec<String> = a.pids.iter().map(|p| p.to_string()).collect();
            format!(
                "{{\"id\":{},\"name\":{},\"icon\":{},\"runtime_badge\":{},\"cpu_pct\":{},\"rss_bytes\":{},\"threads\":{},\"count\":{},\"pids\":[{}]}}",
                escape_json_str(&a.id),
                escape_json_str(&a.name),
                escape_json_str(&a.icon),
                escape_json_str(&a.runtime_badge),
                fmt_f64(a.cpu_pct),
                a.rss_bytes,
                a.threads,
                a.pids.len(),
                pids_str.join(",")
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_exec_basename() {
        assert_eq!(
            exec_basename("/usr/bin/firefox %u"),
            Some("firefox".to_string())
        );
        assert_eq!(
            exec_basename("env FOO=1 /opt/app/my-app --flag"),
            Some("my-app".to_string())
        );
    }
}
