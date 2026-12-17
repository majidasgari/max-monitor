use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::json::{escape_json_str, fmt_f64};
use crate::sys_libc::stat_filesystem;

#[derive(Clone, Debug, Default)]
pub struct CpuTimes {
    pub total: u64,
    pub idle: u64,
}

#[derive(Clone, Debug, Default)]
pub struct CpuMetrics {
    pub model: String,
    pub total_pct: f64,
    pub core_pcts: Vec<f64>,
    pub core_freqs_mhz: Vec<u64>,
    pub governor: String,
    pub power_watts: Option<f64>,
    pub load_1: f64,
    pub load_5: f64,
    pub load_15: f64,
    pub uptime_secs: u64,
    pub context_switches_per_sec: f64,
}

#[derive(Clone, Debug, Default)]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub cached_bytes: u64,
    pub buffers_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub zram_orig_bytes: u64,
    pub zram_comp_bytes: u64,
    pub psi_some_avg10: f64,
}

#[derive(Clone, Debug, Default)]
pub struct DiskMount {
    pub device: String,
    pub mount_point: String,
    pub fs_type: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct DiskIoStat {
    pub name: String,
    pub read_bps: f64,
    pub write_bps: f64,
}

#[derive(Clone, Debug, Default)]
pub struct NetIfaceStat {
    pub name: String,
    pub kind: String,
    pub is_up: bool,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub rx_total_bytes: u64,
    pub tx_total_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct BatteryInfo {
    pub name: String,
    pub capacity_pct: u32,
    pub status: String,
    pub power_watts: f64,
    pub health_pct: Option<f64>,
    pub cycle_count: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct SensorReading {
    pub label: String,
    pub kind: String, // "temp" or "fan"
    pub value: f64,
    pub unit: String,
}

pub struct MetricsCollector {
    prev_cpu_total: Option<CpuTimes>,
    prev_cpu_cores: Vec<CpuTimes>,
    prev_ctxt: Option<u64>,
    prev_rapl_uj: Option<u64>,
    prev_disk_sectors: HashMap<String, (u64, u64)>,
    prev_net_bytes: HashMap<String, (u64, u64)>,
    prev_time: Option<Instant>,
    prev_disk_time: Option<Instant>,
    prev_net_time: Option<Instant>,
    cpu_model_cached: String,
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            prev_cpu_total: None,
            prev_cpu_cores: Vec::new(),
            prev_ctxt: None,
            prev_rapl_uj: None,
            prev_disk_sectors: HashMap::new(),
            prev_net_bytes: HashMap::new(),
            prev_time: None,
            prev_disk_time: None,
            prev_net_time: None,
            cpu_model_cached: read_cpu_model(),
        }
    }

    pub fn poll_cpu(&mut self) -> CpuMetrics {
        let now = Instant::now();
        let dt = self
            .prev_time
            .map(|t| now.duration_since(t).as_secs_f64().max(0.05))
            .unwrap_or(1.0);
        self.prev_time = Some(now);
        self.collect_cpu(dt)
    }

    pub fn poll_memory(&self) -> MemoryMetrics {
        collect_memory()
    }

    pub fn poll_storage(&mut self) -> (Vec<DiskMount>, Vec<DiskIoStat>) {
        let now = Instant::now();
        let dt = self
            .prev_disk_time
            .map(|t| now.duration_since(t).as_secs_f64().max(0.05))
            .unwrap_or(1.0);
        self.prev_disk_time = Some(now);
        (collect_mounts(), self.collect_disk_io(dt))
    }

    pub fn poll_network(&mut self) -> Vec<NetIfaceStat> {
        let now = Instant::now();
        let dt = self
            .prev_net_time
            .map(|t| now.duration_since(t).as_secs_f64().max(0.05))
            .unwrap_or(1.0);
        self.prev_net_time = Some(now);
        self.collect_network(dt)
    }

    pub fn poll_batteries(&self) -> Vec<BatteryInfo> {
        collect_batteries()
    }

    pub fn poll_sensors(&self) -> Vec<SensorReading> {
        collect_sensors()
    }

    pub fn poll(
        &mut self,
    ) -> (
        CpuMetrics,
        MemoryMetrics,
        Vec<DiskMount>,
        Vec<DiskIoStat>,
        Vec<NetIfaceStat>,
        Vec<BatteryInfo>,
        Vec<SensorReading>,
    ) {
        let cpu = self.poll_cpu();
        let mem = self.poll_memory();
        let (mounts, disk_io) = self.poll_storage();
        let net = self.poll_network();
        let batteries = self.poll_batteries();
        let sensors = self.poll_sensors();

        (cpu, mem, mounts, disk_io, net, batteries, sensors)
    }

    fn collect_cpu(&mut self, dt: f64) -> CpuMetrics {
        let mut metrics = CpuMetrics {
            model: self.cpu_model_cached.clone(),
            governor: read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
                .unwrap_or_else(|| "unknown".to_string()),
            ..Default::default()
        };

        if let Ok(stat) = fs::read_to_string("/proc/stat") {
            let mut cur_cores = Vec::new();
            for line in stat.lines() {
                if let Some(rest) = line.strip_prefix("cpu ") {
                    let t = parse_cpu_times(rest);
                    if let Some(prev) = &self.prev_cpu_total {
                        metrics.total_pct = calc_cpu_pct(prev, &t);
                    }
                    self.prev_cpu_total = Some(t);
                } else if line.starts_with("cpu") {
                    if let Some(idx_end) = line.find(' ') {
                        if line[3..idx_end].chars().all(|c| c.is_ascii_digit()) {
                            let t = parse_cpu_times(&line[idx_end + 1..]);
                            cur_cores.push(t);
                        }
                    }
                } else if let Some(rest) = line.strip_prefix("ctxt ") {
                    if let Ok(ctxt) = rest.trim().parse::<u64>() {
                        if let Some(prev) = self.prev_ctxt {
                            metrics.context_switches_per_sec =
                                ctxt.saturating_sub(prev) as f64 / dt;
                        }
                        self.prev_ctxt = Some(ctxt);
                    }
                }
            }

            metrics.core_pcts = cur_cores
                .iter()
                .enumerate()
                .map(|(i, cur)| {
                    self.prev_cpu_cores
                        .get(i)
                        .map(|prev| calc_cpu_pct(prev, cur))
                        .unwrap_or(0.0)
                })
                .collect();
            self.prev_cpu_cores = cur_cores;
        }

        // Core frequencies
        for i in 0..metrics.core_pcts.len().max(1) {
            let p = format!("/sys/devices/system/cpu/cpu{i}/cpufreq/scaling_cur_freq");
            let mhz = read_trimmed(&p)
                .and_then(|s| s.parse::<u64>().ok())
                .map(|khz| khz / 1000)
                .unwrap_or(0);
            metrics.core_freqs_mhz.push(mhz);
        }

        // RAPL CPU package power
        if let Some(uj) = read_trimmed("/sys/class/powercap/intel-rapl:0/energy_uj")
            .and_then(|s| s.parse::<u64>().ok())
        {
            if let Some(prev) = self.prev_rapl_uj {
                if uj >= prev {
                    metrics.power_watts = Some((uj - prev) as f64 / 1_000_000.0 / dt);
                }
            }
            self.prev_rapl_uj = Some(uj);
        }

        if let Ok(la) = fs::read_to_string("/proc/loadavg") {
            let parts: Vec<&str> = la.split_whitespace().collect();
            if parts.len() >= 3 {
                metrics.load_1 = parts[0].parse().unwrap_or(0.0);
                metrics.load_5 = parts[1].parse().unwrap_or(0.0);
                metrics.load_15 = parts[2].parse().unwrap_or(0.0);
            }
        }

        if let Ok(up) = fs::read_to_string("/proc/uptime") {
            if let Some(first) = up.split_whitespace().next() {
                metrics.uptime_secs = first.parse::<f64>().unwrap_or(0.0) as u64;
            }
        }

        metrics
    }

    fn collect_disk_io(&mut self, dt: f64) -> Vec<DiskIoStat> {
        let mut out = Vec::new();
        let Ok(content) = fs::read_to_string("/proc/diskstats") else {
            return out;
        };
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 14 {
                continue;
            }
            let name = parts[2];
            if !is_whole_disk(name) {
                continue;
            }
            let sectors_read: u64 = parts[5].parse().unwrap_or(0);
            let sectors_written: u64 = parts[9].parse().unwrap_or(0);

            let (read_bps, write_bps) = if let Some(&(pr, pw)) = self.prev_disk_sectors.get(name) {
                (
                    sectors_read.saturating_sub(pr) as f64 * 512.0 / dt,
                    sectors_written.saturating_sub(pw) as f64 * 512.0 / dt,
                )
            } else {
                (0.0, 0.0)
            };
            self.prev_disk_sectors
                .insert(name.to_string(), (sectors_read, sectors_written));
            out.push(DiskIoStat {
                name: name.to_string(),
                read_bps,
                write_bps,
            });
        }
        out
    }

    fn collect_network(&mut self, dt: f64) -> Vec<NetIfaceStat> {
        let mut out = Vec::new();
        let Ok(content) = fs::read_to_string("/proc/net/dev") else {
            return out;
        };
        for line in content.lines().skip(2) {
            let Some((iface_raw, rest)) = line.split_once(':') else {
                continue;
            };
            let name = iface_raw.trim();
            if name == "lo" {
                continue;
            }
            let cols: Vec<&str> = rest.split_whitespace().collect();
            if cols.len() < 10 {
                continue;
            }
            let rx_bytes: u64 = cols[0].parse().unwrap_or(0);
            let tx_bytes: u64 = cols[8].parse().unwrap_or(0);
            let (rx_bps, tx_bps) = if let Some(&(prx, ptx)) = self.prev_net_bytes.get(name) {
                (
                    rx_bytes.saturating_sub(prx) as f64 / dt,
                    tx_bytes.saturating_sub(ptx) as f64 / dt,
                )
            } else {
                (0.0, 0.0)
            };
            self.prev_net_bytes
                .insert(name.to_string(), (rx_bytes, tx_bytes));

            let is_up = read_trimmed(&format!("/sys/class/net/{name}/operstate"))
                .map(|s| s == "up")
                .unwrap_or(false);
            let kind = if Path::new(&format!("/sys/class/net/{name}/wireless")).exists() {
                "Wi-Fi"
            } else if name.starts_with("wg") || name.starts_with("tun") || name.starts_with("tap")
            {
                "VPN"
            } else if name.starts_with("docker")
                || name.starts_with("br-")
                || name.starts_with("veth")
            {
                "Virtual"
            } else {
                "Ethernet"
            };

            out.push(NetIfaceStat {
                name: name.to_string(),
                kind: kind.to_string(),
                is_up,
                rx_bps,
                tx_bps,
                rx_total_bytes: rx_bytes,
                tx_total_bytes: tx_bytes,
            });
        }
        out
    }
}

fn read_cpu_model() -> String {
    if let Ok(info) = fs::read_to_string("/proc/cpuinfo") {
        for line in info.lines() {
            if let Some(rest) = line.strip_prefix("model name") {
                if let Some((_, val)) = rest.split_once(':') {
                    return val.trim().to_string();
                }
            }
        }
    }
    "Linux CPU".to_string()
}

fn parse_cpu_times(rest: &str) -> CpuTimes {
    let vals: Vec<u64> = rest
        .split_whitespace()
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    let total: u64 = vals.iter().sum();
    let idle = vals.get(3).copied().unwrap_or(0) + vals.get(4).copied().unwrap_or(0);
    CpuTimes { total, idle }
}

fn calc_cpu_pct(prev: &CpuTimes, cur: &CpuTimes) -> f64 {
    let total_delta = cur.total.saturating_sub(prev.total);
    let idle_delta = cur.idle.saturating_sub(prev.idle);
    if total_delta == 0 {
        return 0.0;
    }
    let active = total_delta.saturating_sub(idle_delta) as f64;
    (active / total_delta as f64 * 100.0).clamp(0.0, 100.0)
}

fn collect_memory() -> MemoryMetrics {
    let mut m = MemoryMetrics::default();
    if let Ok(content) = fs::read_to_string("/proc/meminfo") {
        let mut mem_free = 0u64;
        for line in content.lines() {
            let Some((k, v)) = line.split_once(':') else {
                continue;
            };
            let kb: u64 = v
                .split_whitespace()
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            let bytes = kb * 1024;
            match k.trim() {
                "MemTotal" => m.total_bytes = bytes,
                "MemFree" => mem_free = bytes,
                "MemAvailable" => m.available_bytes = bytes,
                "Buffers" => m.buffers_bytes = bytes,
                "Cached" => m.cached_bytes = bytes,
                "SwapTotal" => m.swap_total_bytes = bytes,
                "SwapFree" => m.swap_used_bytes = m.swap_total_bytes.saturating_sub(bytes),
                _ => {}
            }
        }
        if m.available_bytes > 0 {
            m.used_bytes = m.total_bytes.saturating_sub(m.available_bytes);
        } else {
            m.used_bytes = m
                .total_bytes
                .saturating_sub(mem_free + m.buffers_bytes + m.cached_bytes);
        }
    }

    // ZRAM stats
    if let Ok(entries) = fs::read_dir("/sys/block") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("zram") {
                if let Some(mm) = read_trimmed(&format!("/sys/block/{name}/mm_stat")) {
                    let cols: Vec<u64> = mm
                        .split_whitespace()
                        .filter_map(|s| s.parse().ok())
                        .collect();
                    if cols.len() >= 2 {
                        m.zram_orig_bytes += cols[0];
                        m.zram_comp_bytes += cols[1];
                    }
                }
            }
        }
    }

    // PSI memory pressure
    if let Ok(psi) = fs::read_to_string("/proc/pressure/memory") {
        for line in psi.lines() {
            if line.starts_with("some ") {
                for tok in line.split_whitespace() {
                    if let Some(val) = tok.strip_prefix("avg10=") {
                        m.psi_some_avg10 = val.parse().unwrap_or(0.0);
                    }
                }
            }
        }
    }

    m
}

fn collect_mounts() -> Vec<DiskMount> {
    let mut out = Vec::new();
    let Ok(content) = fs::read_to_string("/proc/mounts") else {
        return out;
    };
    let mut seen_mounts = std::collections::HashSet::new();
    for line in content.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 3 {
            continue;
        }
        let device = cols[0];
        let mount = cols[1];
        let fs_type = cols[2];
        if !device.starts_with("/dev/") {
            continue;
        }
        if device.starts_with("/dev/loop") || mount.starts_with("/snap/") {
            continue;
        }
        if !seen_mounts.insert(mount.to_string()) {
            continue;
        }
        if let Some((total, used, free)) = stat_filesystem(mount) {
            if total > 0 {
                out.push(DiskMount {
                    device: device.to_string(),
                    mount_point: mount.to_string(),
                    fs_type: fs_type.to_string(),
                    total_bytes: total,
                    used_bytes: used,
                    free_bytes: free,
                });
            }
        }
    }
    out
}

fn is_whole_disk(name: &str) -> bool {
    if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("dm-") {
        return false;
    }
    if name.starts_with("nvme") {
        return !name.contains('p') || name.ends_with("n1");
    }
    // sdX / vdX / hdX without trailing partition digit
    !name.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(true)
}

fn collect_batteries() -> Vec<BatteryInfo> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let base = format!("/sys/class/power_supply/{name}");
        let capacity_pct = read_trimmed(&format!("{base}/capacity"))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let status =
            read_trimmed(&format!("{base}/status")).unwrap_or_else(|| "Unknown".to_string());
        let power_uw = read_trimmed(&format!("{base}/power_now"))
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        let energy_full = read_trimmed(&format!("{base}/energy_full"))
            .and_then(|s| s.parse::<f64>().ok());
        let energy_design = read_trimmed(&format!("{base}/energy_full_design"))
            .and_then(|s| s.parse::<f64>().ok());
        let health_pct = match (energy_full, energy_design) {
            (Some(f), Some(d)) if d > 0.0 => Some((f / d * 100.0).clamp(0.0, 100.0)),
            _ => None,
        };
        let cycle_count = read_trimmed(&format!("{base}/cycle_count"))
            .and_then(|s| s.parse::<u64>().ok());
        out.push(BatteryInfo {
            name,
            capacity_pct,
            status,
            power_watts: power_uw / 1_000_000.0,
            health_pct,
            cycle_count,
        });
    }
    out
}

fn collect_sensors() -> Vec<SensorReading> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/hwmon") else {
        return out;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let chip = read_trimmed(&dir.join("name").to_string_lossy())
            .unwrap_or_else(|| entry.file_name().to_string_lossy().to_string());
        let Ok(files) = fs::read_dir(&dir) else {
            continue;
        };
        for f in files.flatten() {
            let fname = f.file_name().to_string_lossy().to_string();
            if fname.starts_with("temp") && fname.ends_with("_input") {
                if let Some(mdeg) =
                    read_trimmed(&f.path().to_string_lossy()).and_then(|s| s.parse::<f64>().ok())
                {
                    let label_file = fname.replace("_input", "_label");
                    let sub = read_trimmed(&dir.join(label_file).to_string_lossy())
                        .unwrap_or_else(|| fname.trim_end_matches("_input").to_string());
                    out.push(SensorReading {
                        label: format!("{chip} • {sub}"),
                        kind: "temp".to_string(),
                        value: mdeg / 1000.0,
                        unit: "°C".to_string(),
                    });
                }
            } else if fname.starts_with("fan") && fname.ends_with("_input") {
                if let Some(rpm) =
                    read_trimmed(&f.path().to_string_lossy()).and_then(|s| s.parse::<f64>().ok())
                {
                    let label_file = fname.replace("_input", "_label");
                    let sub = read_trimmed(&dir.join(label_file).to_string_lossy())
                        .unwrap_or_else(|| fname.trim_end_matches("_input").to_string());
                    out.push(SensorReading {
                        label: format!("{chip} • {sub}"),
                        kind: "fan".to_string(),
                        value: rpm,
                        unit: "RPM".to_string(),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.label.cmp(&b.label));
    out
}

pub fn read_trimmed(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

pub fn cpu_to_json(c: &CpuMetrics) -> String {
    let cores: Vec<String> = c.core_pcts.iter().map(|v| fmt_f64(*v)).collect();
    let freqs: Vec<String> = c.core_freqs_mhz.iter().map(|v| v.to_string()).collect();
    let power = c
        .power_watts
        .map(fmt_f64)
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"model\":{},\"total_pct\":{},\"core_pcts\":[{}],\"core_freqs_mhz\":[{}],\"governor\":{},\"power_watts\":{},\"load_1\":{},\"load_5\":{},\"load_15\":{},\"uptime_secs\":{},\"context_switches_per_sec\":{}}}",
        escape_json_str(&c.model),
        fmt_f64(c.total_pct),
        cores.join(","),
        freqs.join(","),
        escape_json_str(&c.governor),
        power,
        fmt_f64(c.load_1),
        fmt_f64(c.load_5),
        fmt_f64(c.load_15),
        c.uptime_secs,
        fmt_f64(c.context_switches_per_sec)
    )
}

pub fn memory_to_json(m: &MemoryMetrics) -> String {
    format!(
        "{{\"total_bytes\":{},\"used_bytes\":{},\"available_bytes\":{},\"cached_bytes\":{},\"buffers_bytes\":{},\"swap_total_bytes\":{},\"swap_used_bytes\":{},\"zram_orig_bytes\":{},\"zram_comp_bytes\":{},\"psi_some_avg10\":{}}}",
        m.total_bytes,
        m.used_bytes,
        m.available_bytes,
        m.cached_bytes,
        m.buffers_bytes,
        m.swap_total_bytes,
        m.swap_used_bytes,
        m.zram_orig_bytes,
        m.zram_comp_bytes,
        fmt_f64(m.psi_some_avg10)
    )
}

pub fn mounts_to_json(mounts: &[DiskMount]) -> String {
    let items: Vec<String> = mounts
        .iter()
        .map(|d| {
            format!(
                "{{\"device\":{},\"mount_point\":{},\"fs_type\":{},\"total_bytes\":{},\"used_bytes\":{},\"free_bytes\":{}}}",
                escape_json_str(&d.device),
                escape_json_str(&d.mount_point),
                escape_json_str(&d.fs_type),
                d.total_bytes,
                d.used_bytes,
                d.free_bytes
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn disk_io_to_json(disks: &[DiskIoStat]) -> String {
    let items: Vec<String> = disks
        .iter()
        .map(|d| {
            format!(
                "{{\"name\":{},\"read_bps\":{},\"write_bps\":{}}}",
                escape_json_str(&d.name),
                fmt_f64(d.read_bps),
                fmt_f64(d.write_bps)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn net_to_json(nets: &[NetIfaceStat]) -> String {
    let items: Vec<String> = nets
        .iter()
        .map(|n| {
            format!(
                "{{\"name\":{},\"kind\":{},\"is_up\":{},\"rx_bps\":{},\"tx_bps\":{},\"rx_total_bytes\":{},\"tx_total_bytes\":{}}}",
                escape_json_str(&n.name),
                escape_json_str(&n.kind),
                if n.is_up { "true" } else { "false" },
                fmt_f64(n.rx_bps),
                fmt_f64(n.tx_bps),
                n.rx_total_bytes,
                n.tx_total_bytes
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn batteries_to_json(bats: &[BatteryInfo]) -> String {
    let items: Vec<String> = bats
        .iter()
        .map(|b| {
            let health = b
                .health_pct
                .map(fmt_f64)
                .unwrap_or_else(|| "null".to_string());
            let cycles = b
                .cycle_count
                .map(|c| c.to_string())
                .unwrap_or_else(|| "null".to_string());
            format!(
                "{{\"name\":{},\"capacity_pct\":{},\"status\":{},\"power_watts\":{},\"health_pct\":{},\"cycle_count\":{}}}",
                escape_json_str(&b.name),
                b.capacity_pct,
                escape_json_str(&b.status),
                fmt_f64(b.power_watts),
                health,
                cycles
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

pub fn sensors_to_json(sensors: &[SensorReading]) -> String {
    let items: Vec<String> = sensors
        .iter()
        .map(|s| {
            format!(
                "{{\"label\":{},\"kind\":{},\"value\":{},\"unit\":{}}}",
                escape_json_str(&s.label),
                escape_json_str(&s.kind),
                fmt_f64(s.value),
                escape_json_str(&s.unit)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_pct_calculation_works() {
        let prev = CpuTimes {
            total: 1000,
            idle: 500,
        };
        let cur = CpuTimes {
            total: 1200,
            idle: 550,
        };
        let pct = calc_cpu_pct(&prev, &cur);
        assert!((pct - 75.0).abs() < 0.01);
    }

    #[test]
    fn whole_disk_filter_skips_partitions() {
        assert!(is_whole_disk("sda"));
        assert!(!is_whole_disk("sda1"));
        assert!(is_whole_disk("nvme0n1"));
        assert!(!is_whole_disk("nvme0n1p2"));
        assert!(!is_whole_disk("loop0"));
    }
}
