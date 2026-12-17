use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::json::escape_json_str;

#[derive(Clone, Debug)]
pub struct ServiceUnit {
    pub unit: String,
    pub load: String,
    pub active: String,
    pub sub: String,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct BootBlameEntry {
    pub time_str: String,
    pub time_ms: f64,
    pub unit: String,
}

#[derive(Clone, Debug)]
pub struct AutostartEntry {
    pub filename: String,
    pub name: String,
    pub exec: String,
    pub enabled: bool,
    pub path: String,
}

pub fn validate_unit_name(unit: &str) -> Result<(), String> {
    if unit.is_empty() || unit.len() > 256 {
        return Err("Invalid unit name length".to_string());
    }
    if unit
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '-' | ':'))
    {
        Ok(())
    } else {
        Err("Unit name contains disallowed characters".to_string())
    }
}

pub fn list_services(scope: &str) -> Vec<ServiceUnit> {
    let mut cmd = Command::new("systemctl");
    if scope == "user" {
        cmd.arg("--user");
    }
    cmd.args([
        "list-units",
        "--type=service",
        "--all",
        "--no-pager",
        "--no-legend",
        "--plain",
    ]);
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut units = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.splitn(5, char::is_whitespace).collect();
        if parts.len() < 4 {
            continue;
        }
        // Filter empty tokens from consecutive whitespace
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.len() < 4 {
            continue;
        }
        let unit = tokens[0].to_string();
        let load = tokens[1].to_string();
        let active = tokens[2].to_string();
        let sub = tokens[3].to_string();
        let description = if tokens.len() > 4 {
            tokens[4..].join(" ")
        } else {
            String::new()
        };
        units.push(ServiceUnit {
            unit,
            load,
            active,
            sub,
            description,
        });
    }
    units
}

pub fn service_action(scope: &str, unit: &str, action: &str) -> Result<(), String> {
    validate_unit_name(unit)?;
    if !matches!(
        action,
        "start" | "stop" | "restart" | "enable" | "disable"
    ) {
        return Err(format!("Unsupported service action: {action}"));
    }

    let out = if scope == "user" {
        Command::new("systemctl")
            .args(["--user", action, unit])
            .output()
            .map_err(|e| format!("Failed to run systemctl: {e}"))?
    } else {
        // System services escalate cleanly via pkexec/Polkit
        Command::new("pkexec")
            .args(["systemctl", action, unit])
            .output()
            .map_err(|e| format!("Failed to run pkexec systemctl: {e}"))?
    };

    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn service_logs(scope: &str, unit: &str, lines: u32) -> Vec<String> {
    if validate_unit_name(unit).is_err() {
        return vec!["Invalid unit name".to_string()];
    }
    let n = lines.clamp(10, 500).to_string();
    let mut cmd = Command::new("journalctl");
    if scope == "user" {
        cmd.arg("--user-unit");
    } else {
        cmd.arg("-u");
    }
    cmd.args([unit, "-n", &n, "--no-pager", "-o", "short-iso"]);
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|s| s.to_string())
        .collect()
}

pub fn boot_analyze_blame() -> Vec<BootBlameEntry> {
    let Ok(out) = Command::new("systemd-analyze").arg("blame").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut entries = Vec::new();
    for line in text.lines().take(40) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((time_part, unit_part)) = trimmed.split_once(' ') else {
            continue;
        };
        let time_str = time_part.trim().to_string();
        let unit = unit_part.trim().to_string();
        let time_ms = parse_systemd_time_ms(&time_str);
        entries.push(BootBlameEntry {
            time_str,
            time_ms,
            unit,
        });
    }
    entries
}

fn parse_systemd_time_ms(s: &str) -> f64 {
    if let Some(ms) = s.strip_suffix("ms") {
        ms.parse().unwrap_or(0.0)
    } else if let Some(sec) = s.strip_suffix('s') {
        sec.parse::<f64>().unwrap_or(0.0) * 1000.0
    } else {
        0.0
    }
}

pub fn list_autostart() -> Vec<AutostartEntry> {
    let Some(dir) = autostart_dir() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
            continue;
        }
        let filename = entry.file_name().to_string_lossy().to_string();
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let mut name = filename.clone();
        let mut exec = String::new();
        let mut hidden = false;
        for line in content.lines() {
            if let Some(v) = line.strip_prefix("Name=") {
                name = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Exec=") {
                exec = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Hidden=") {
                hidden = v.trim().eq_ignore_ascii_case("true");
            } else if let Some(v) = line.strip_prefix("X-GNOME-Autostart-enabled=") {
                if v.trim().eq_ignore_ascii_case("false") {
                    hidden = true;
                }
            }
        }
        out.push(AutostartEntry {
            filename,
            name,
            exec,
            enabled: !hidden,
            path: path.to_string_lossy().to_string(),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn toggle_autostart(filename: &str, enabled: bool) -> Result<(), String> {
    if filename.contains('/') || filename.contains("..") || !filename.ends_with(".desktop") {
        return Err("Invalid autostart filename".to_string());
    }
    let dir = autostart_dir().ok_or_else(|| "Cannot locate XDG config dir".to_string())?;
    let path = dir.join(filename);
    let content = fs::read_to_string(&path).map_err(|e| format!("Cannot read {filename}: {e}"))?;
    let hidden_val = if enabled { "false" } else { "true" };
    let mut new_lines = Vec::new();
    let mut found_hidden = false;
    for line in content.lines() {
        if line.starts_with("Hidden=") {
            new_lines.push(format!("Hidden={hidden_val}"));
            found_hidden = true;
        } else {
            new_lines.push(line.to_string());
        }
    }
    if !found_hidden {
        new_lines.push(format!("Hidden={hidden_val}"));
    }
    fs::write(&path, new_lines.join("\n") + "\n")
        .map_err(|e| format!("Failed to update {filename}: {e}"))
}

fn autostart_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("autostart"));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config").join("autostart"))
}

pub fn services_to_json(units: &[ServiceUnit]) -> String {
    let items: Vec<String> = units
        .iter()
        .map(|u| {
            format!(
                "{{\"unit\":{},\"load\":{},\"active\":{},\"sub\":{},\"description\":{}}}",
                escape_json_str(&u.unit),
                escape_json_str(&u.load),
                escape_json_str(&u.active),
                escape_json_str(&u.sub),
                escape_json_str(&u.description)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn logs_to_json(lines: &[String]) -> String {
    let items: Vec<String> = lines.iter().map(|l| escape_json_str(l)).collect();
    format!("[{}]", items.join(","))
}

pub fn boot_blame_to_json(entries: &[BootBlameEntry]) -> String {
    let items: Vec<String> = entries
        .iter()
        .map(|e| {
            format!(
                "{{\"time_str\":{},\"time_ms\":{:.1},\"unit\":{}}}",
                escape_json_str(&e.time_str),
                e.time_ms,
                escape_json_str(&e.unit)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn autostart_to_json(entries: &[AutostartEntry]) -> String {
    let items: Vec<String> = entries
        .iter()
        .map(|e| {
            format!(
                "{{\"filename\":{},\"name\":{},\"exec\":{},\"enabled\":{},\"path\":{}}}",
                escape_json_str(&e.filename),
                escape_json_str(&e.name),
                escape_json_str(&e.exec),
                if e.enabled { "true" } else { "false" },
                escape_json_str(&e.path)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_systemd_unit_names() {
        assert!(validate_unit_name("nginx.service").is_ok());
        assert!(validate_unit_name("user@1000.service").is_ok());
        assert!(validate_unit_name("foo; rm -rf /").is_err());
        assert!(validate_unit_name("").is_err());
    }

    #[test]
    fn parses_systemd_analyze_times() {
        assert!((parse_systemd_time_ms("342ms") - 342.0).abs() < 0.1);
        assert!((parse_systemd_time_ms("1.500s") - 1500.0).abs() < 0.1);
    }
}
