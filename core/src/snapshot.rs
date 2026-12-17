use crate::gpu::GpuInfo;
use crate::metrics::{CpuMetrics, DiskMount, MemoryMetrics, NetIfaceStat, SensorReading};
use crate::process::ProcessInfo;

pub fn build_diagnostic_markdown(
    cpu: &CpuMetrics,
    mem: &MemoryMetrics,
    gpus: &[GpuInfo],
    mounts: &[DiskMount],
    nets: &[NetIfaceStat],
    sensors: &[SensorReading],
    procs: &[ProcessInfo],
) -> String {
    let mut md = String::new();
    md.push_str("# Max Monitor — Diagnostic Snapshot\n\n");

    let mem_total_gb = mem.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let mem_used_gb = mem.used_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    md.push_str("## System Summary\n");
    md.push_str(&format!("- **CPU**: {} ({:.1}% used, governor: `{}`)\n", cpu.model, cpu.total_pct, cpu.governor));
    md.push_str(&format!("- **Load Average**: {:.2}, {:.2}, {:.2}\n", cpu.load_1, cpu.load_5, cpu.load_15));
    md.push_str(&format!("- **Memory**: {:.2} GiB / {:.2} GiB (PSI avg10: {:.2})\n", mem_used_gb, mem_total_gb, mem.psi_some_avg10));
    md.push_str(&format!("- **Uptime**: {} seconds\n\n", cpu.uptime_secs));

    if !gpus.is_empty() {
        md.push_str("## GPUs\n");
        for g in gpus {
            md.push_str(&format!(
                "- **{}** ({}): {:.0}% util, {:.0}/{:.0} MiB VRAM, {:.0}°C\n",
                g.name, g.vendor, g.util_pct, g.vram_used_mb, g.vram_total_mb, g.temp_c
            ));
        }
        md.push('\n');
    }

    md.push_str("## Storage Mounts\n");
    for m in mounts {
        let total_gb = m.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let used_gb = m.used_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        md.push_str(&format!(
            "- `{}` ({}) on `{}`: {:.1} / {:.1} GiB\n",
            m.device, m.fs_type, m.mount_point, used_gb, total_gb
        ));
    }
    md.push('\n');

    md.push_str("## Network Interfaces\n");
    for n in nets {
        md.push_str(&format!(
            "- `{}` ({}, {}): RX {:.1} KB/s | TX {:.1} KB/s\n",
            n.name,
            n.kind,
            if n.is_up { "UP" } else { "DOWN" },
            n.rx_bps / 1024.0,
            n.tx_bps / 1024.0
        ));
    }
    md.push('\n');

    if !sensors.is_empty() {
        md.push_str("## Key Sensors\n");
        for s in sensors.iter().take(12) {
            md.push_str(&format!("- {}: {:.1} {}\n", s.label, s.value, s.unit));
        }
        md.push('\n');
    }

    md.push_str("## Top 10 Processes by CPU/RAM\n");
    md.push_str("| PID | Name | Badge | CPU% | RAM (MiB) |\n");
    md.push_str("|---:|---|---|---:|---:|\n");
    for p in procs.iter().take(10) {
        md.push_str(&format!(
            "| {} | {} | {} | {:.1}% | {:.1} |\n",
            p.pid,
            p.name.replace('|', "\\|"),
            p.runtime_badge,
            p.cpu_pct,
            p.rss_bytes as f64 / (1024.0 * 1024.0)
        ));
    }

    md
}
