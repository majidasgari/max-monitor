use std::process::Command;

use crate::json::escape_json_str;

#[derive(Clone, Debug)]
pub struct SystemLogEntry {
    pub ts: String,
    pub unit: String,
    pub priority: u8,
    pub message: String,
}

pub fn collect_system_logs(source: &str, max_priority: u8, lines: u32) -> Vec<SystemLogEntry> {
    let n = lines.clamp(20, 1000).to_string();
    let prio = max_priority.min(7).to_string();

    let mut cmd = Command::new("journalctl");
    match source {
        "kernel" => {
            cmd.arg("-k");
        }
        "boot" => {
            cmd.arg("-b");
        }
        "user" => {
            cmd.arg("--user");
        }
        "auth" => {
            cmd.args(["SYSLOG_FACILITY=4", "SYSLOG_FACILITY=10"]);
        }
        _ => {}
    }

    cmd.args(["-p", &prio, "-n", &n, "--no-pager", "-o", "short-iso"]);
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut entries = Vec::new();
    for line in text.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("-- ") {
            continue;
        }
        if let Some(parsed) = parse_short_iso_line(trimmed, max_priority) {
            entries.push(parsed);
        }
    }
    entries
}

pub fn parse_short_iso_line(line: &str, default_prio: u8) -> Option<SystemLogEntry> {
    // Format: 2026-12-17T18:30:00+0330 hostname unit[pid]: message
    let mut parts = line.splitn(3, ' ');
    let ts = parts.next()?.to_string();
    let _host = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    let (unit, message) = if let Some((u, m)) = rest.split_once(": ") {
        (u.to_string(), m.to_string())
    } else {
        ("system".to_string(), rest.to_string())
    };

    let lower = message.to_lowercase();
    let priority = if lower.contains("error") || lower.contains("failed") || lower.contains("panic") || lower.contains("fatal") {
        3
    } else if lower.contains("warn") {
        4
    } else {
        default_prio.min(6)
    };

    Some(SystemLogEntry {
        ts,
        unit,
        priority,
        message,
    })
}

pub fn system_logs_to_json(entries: &[SystemLogEntry]) -> String {
    let items: Vec<String> = entries
        .iter()
        .map(|e| {
            format!(
                "{{\"ts\":{},\"unit\":{},\"priority\":{},\"message\":{}}}",
                escape_json_str(&e.ts),
                escape_json_str(&e.unit),
                e.priority,
                escape_json_str(&e.message)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_journalctl_short_iso_line() {
        let line = "2026-12-17T18:30:00+0330 myhost systemd[1]: Failed to start foo.service";
        let e = parse_short_iso_line(line, 6).unwrap();
        assert_eq!(e.ts, "2026-12-17T18:30:00+0330");
        assert_eq!(e.unit, "systemd[1]");
        assert_eq!(e.priority, 3);
        assert!(e.message.contains("Failed to start"));
    }
}
