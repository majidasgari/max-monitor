use std::fs;
use std::process::Command;
use std::sync::OnceLock;

use crate::json::{escape_json_str, fmt_f64};
use crate::metrics::read_trimmed;

static HAS_NVIDIA_SMI: OnceLock<bool> = OnceLock::new();

#[derive(Clone, Debug, Default)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: String, // "NVIDIA", "AMD", "Intel"
    pub util_pct: f64,
    pub vram_used_mb: f64,
    pub vram_total_mb: f64,
    pub temp_c: f64,
    pub power_watts: f64,
    pub fan_pct: Option<f64>,
}

pub fn collect_gpus() -> Vec<GpuInfo> {
    let has_nv = *HAS_NVIDIA_SMI.get_or_init(|| {
        Command::new("nvidia-smi")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    });
    let mut gpus = if has_nv {
        collect_nvidia_gpus()
    } else {
        Vec::new()
    };
    if gpus.is_empty() {
        gpus.extend(collect_drm_gpus());
    }
    gpus
}

fn collect_nvidia_gpus() -> Vec<GpuInfo> {
    let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw,fan.speed",
            "--format=csv,noheader,nounits",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut gpus = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if cols.len() < 6 {
            continue;
        }
        gpus.push(GpuInfo {
            name: cols[0].to_string(),
            vendor: "NVIDIA".to_string(),
            util_pct: cols[1].parse().unwrap_or(0.0),
            vram_used_mb: cols[2].parse().unwrap_or(0.0),
            vram_total_mb: cols[3].parse().unwrap_or(0.0),
            temp_c: cols[4].parse().unwrap_or(0.0),
            power_watts: cols[5].parse().unwrap_or(0.0),
            fan_pct: cols.get(6).and_then(|s| s.parse().ok()),
        });
    }
    gpus
}

fn collect_drm_gpus() -> Vec<GpuInfo> {
    let mut gpus = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return gpus;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let dev = entry.path().join("device");
        let Some(vendor_id) = read_trimmed(&dev.join("vendor").to_string_lossy()) else {
            continue;
        };
        let vendor = match vendor_id.as_str() {
            "0x1002" => "AMD",
            "0x8086" => "Intel",
            "0x10de" => "NVIDIA",
            _ => continue,
        };
        let util_pct = read_trimmed(&dev.join("gpu_busy_percent").to_string_lossy())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        let vram_used_mb = read_trimmed(&dev.join("mem_info_vram_used").to_string_lossy())
            .and_then(|s| s.parse::<f64>().ok())
            .map(|b| b / (1024.0 * 1024.0))
            .unwrap_or(0.0);
        let vram_total_mb = read_trimmed(&dev.join("mem_info_vram_total").to_string_lossy())
            .and_then(|s| s.parse::<f64>().ok())
            .map(|b| b / (1024.0 * 1024.0))
            .unwrap_or(0.0);

        let mut temp_c = 0.0;
        if let Ok(hwmons) = fs::read_dir(dev.join("hwmon")) {
            for hw in hwmons.flatten() {
                if let Some(mdeg) = read_trimmed(&hw.path().join("temp1_input").to_string_lossy())
                    .and_then(|s| s.parse::<f64>().ok())
                {
                    temp_c = mdeg / 1000.0;
                    break;
                }
            }
        }

        gpus.push(GpuInfo {
            name: format!("{vendor} Graphics ({name})"),
            vendor: vendor.to_string(),
            util_pct,
            vram_used_mb,
            vram_total_mb,
            temp_c,
            power_watts: 0.0,
            fan_pct: None,
        });
    }
    gpus
}

pub fn gpus_to_json(gpus: &[GpuInfo]) -> String {
    let items: Vec<String> = gpus
        .iter()
        .map(|g| {
            let fan = g.fan_pct.map(fmt_f64).unwrap_or_else(|| "null".to_string());
            format!(
                "{{\"name\":{},\"vendor\":{},\"util_pct\":{},\"vram_used_mb\":{},\"vram_total_mb\":{},\"temp_c\":{},\"power_watts\":{},\"fan_pct\":{}}}",
                escape_json_str(&g.name),
                escape_json_str(&g.vendor),
                fmt_f64(g.util_pct),
                fmt_f64(g.vram_used_mb),
                fmt_f64(g.vram_total_mb),
                fmt_f64(g.temp_c),
                fmt_f64(g.power_watts),
                fan
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}
