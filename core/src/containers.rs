use std::process::Command;

use crate::json::escape_json_str;

#[derive(Clone, Debug)]
pub struct ContainerInfo {
    pub runtime: String, // "docker" or "podman"
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
}

pub fn validate_container_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > 128 {
        return Err("Invalid container ID".to_string());
    }
    if id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        Ok(())
    } else {
        Err("Container ID contains disallowed characters".to_string())
    }
}

pub fn list_containers() -> Vec<ContainerInfo> {
    let mut all = Vec::new();
    for runtime in ["docker", "podman"] {
        let Ok(out) = Command::new(runtime)
            .args([
                "ps",
                "-a",
                "--format",
                "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.State}}\t{{.Status}}",
            ])
            .output()
        else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 5 {
                continue;
            }
            all.push(ContainerInfo {
                runtime: runtime.to_string(),
                id: cols[0].to_string(),
                name: cols[1].to_string(),
                image: cols[2].to_string(),
                state: cols[3].to_string(),
                status: cols[4].to_string(),
            });
        }
    }
    all
}

pub fn container_action(runtime: &str, id: &str, action: &str) -> Result<(), String> {
    if !matches!(runtime, "docker" | "podman") {
        return Err("Unsupported container runtime".to_string());
    }
    validate_container_id(id)?;
    if !matches!(action, "start" | "stop" | "restart") {
        return Err(format!("Unsupported container action: {action}"));
    }
    let out = Command::new(runtime)
        .args([action, id])
        .output()
        .map_err(|e| format!("Failed to run {runtime}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn containers_to_json(list: &[ContainerInfo]) -> String {
    let items: Vec<String> = list
        .iter()
        .map(|c| {
            format!(
                "{{\"runtime\":{},\"id\":{},\"name\":{},\"image\":{},\"state\":{},\"status\":{}}}",
                escape_json_str(&c.runtime),
                escape_json_str(&c.id),
                escape_json_str(&c.name),
                escape_json_str(&c.image),
                escape_json_str(&c.state),
                escape_json_str(&c.status)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_container_ids() {
        assert!(validate_container_id("a1b2c3d4e5f6").is_ok());
        assert!(validate_container_id("my_container-1").is_ok());
        assert!(validate_container_id("bad;id").is_err());
    }
}
