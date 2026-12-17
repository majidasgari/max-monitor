use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::about::{about_pc_to_json, collect_about_pc};
use crate::apps::{applications_to_json, group_applications};
use crate::containers::{container_action, containers_to_json, list_containers};
use crate::gpu::{collect_gpus, gpus_to_json};
use crate::history::{SpikeHistory, SpikeSample};
use crate::json::action_result;
use crate::logs::{collect_system_logs, system_logs_to_json};
use crate::metrics::{
    batteries_to_json, cpu_to_json, disk_io_to_json, memory_to_json, mounts_to_json, net_to_json,
    sensors_to_json, MetricsCollector,
};
use crate::ports::{collect_open_ports, ports_to_json};
use crate::process::{
    apply_affinity, apply_cgroup_limit, apply_nice, detail_to_json, inspect_process,
    perform_process_action, processes_to_json, ProcessCollector,
};
use crate::snapshot::build_diagnostic_markdown;
use crate::systemd::{
    autostart_to_json, boot_analyze_blame, boot_blame_to_json, list_autostart, list_services,
    logs_to_json, service_action, service_logs, services_to_json, toggle_autostart,
};

pub struct MmEngine {
    pub metrics: MetricsCollector,
    pub processes: ProcessCollector,
    pub history: SpikeHistory,
}

impl MmEngine {
    pub fn new() -> Self {
        Self {
            metrics: MetricsCollector::new(),
            processes: ProcessCollector::new(),
            history: SpikeHistory::new(1800),
        }
    }

    pub fn poll_all_json(&mut self) -> String {
        self.poll_section_json(0x1FF)
    }

    pub fn poll_section_json(&mut self, mask: u32) -> String {
        const POLL_CPU: u32 = 1 << 1;
        const POLL_MEMORY: u32 = 1 << 2;
        const POLL_GPU: u32 = 1 << 3;
        const POLL_STORAGE: u32 = 1 << 4;
        const POLL_NETWORK: u32 = 1 << 5;
        const POLL_BATTERY: u32 = 1 << 6;
        const POLL_PROCESSES: u32 = 1 << 7;
        const POLL_SPIKE: u32 = 1 << 8;

        // Temperatures/sensors are always polled for thermal monitoring & alerts.
        let sensors = self.metrics.poll_sensors();

        let mut parts = Vec::with_capacity(9);
        parts.push(format!("\"sensors\":{}", sensors_to_json(&sensors)));

        let cpu_opt = if (mask & (POLL_CPU | POLL_SPIKE)) != 0 {
            let c = self.metrics.poll_cpu();
            parts.push(format!("\"cpu\":{}", cpu_to_json(&c)));
            Some(c)
        } else {
            None
        };

        let mem_opt = if (mask & (POLL_MEMORY | POLL_SPIKE)) != 0 {
            let m = self.metrics.poll_memory();
            parts.push(format!("\"memory\":{}", memory_to_json(&m)));
            Some(m)
        } else {
            None
        };

        if (mask & POLL_GPU) != 0 {
            let gpus = collect_gpus();
            parts.push(format!("\"gpus\":{}", gpus_to_json(&gpus)));
        }

        if (mask & POLL_STORAGE) != 0 {
            let (mounts, disk_io) = self.metrics.poll_storage();
            parts.push(format!("\"mounts\":{}", mounts_to_json(&mounts)));
            parts.push(format!("\"disk_io\":{}", disk_io_to_json(&disk_io)));
        }

        if (mask & POLL_NETWORK) != 0 {
            let net = self.metrics.poll_network();
            parts.push(format!("\"network\":{}", net_to_json(&net)));
        }

        if (mask & POLL_BATTERY) != 0 {
            let bats = self.metrics.poll_batteries();
            parts.push(format!("\"batteries\":{}", batteries_to_json(&bats)));
        }

        let procs_opt = if (mask & (POLL_PROCESSES | POLL_SPIKE)) != 0 {
            let p = self.processes.poll();
            parts.push(format!(
                "\"processes\":{}",
                processes_to_json(&p, &self.processes)
            ));
            let apps = group_applications(&p);
            parts.push(format!("\"applications\":{}", applications_to_json(&apps)));
            Some(p)
        } else {
            None
        };

        if (mask & POLL_SPIKE) != 0 {
            if let (Some(cpu), Some(mem), Some(procs)) = (&cpu_opt, &mem_opt, &procs_opt) {
                let ram_pct = if mem.total_bytes > 0 {
                    mem.used_bytes as f64 / mem.total_bytes as f64 * 100.0
                } else {
                    0.0
                };
                let top_cpu = procs.first();
                let top_ram = procs.iter().max_by_key(|p| p.rss_bytes);
                self.history.push(SpikeSample {
                    timestamp_sec: SpikeHistory::now_epoch_secs(),
                    cpu_pct: cpu.total_pct,
                    ram_pct,
                    top_cpu_proc: top_cpu.map(|p| p.name.clone()).unwrap_or_default(),
                    top_cpu_pct: top_cpu.map(|p| p.cpu_pct).unwrap_or(0.0),
                    top_ram_proc: top_ram.map(|p| p.name.clone()).unwrap_or_default(),
                    top_ram_mb: top_ram
                        .map(|p| p.rss_bytes as f64 / (1024.0 * 1024.0))
                        .unwrap_or(0.0),
                });
            }
        }

        format!("{{{}}}", parts.join(","))
    }

    pub fn diagnostic_markdown(&mut self) -> String {
        let (cpu, mem, mounts, _disk_io, net, _batteries, sensors) = self.metrics.poll();
        let gpus = collect_gpus();
        let procs = self.processes.poll();
        build_diagnostic_markdown(&cpu, &mem, &gpus, &mounts, &net, &sensors, &procs)
    }
}

impl Default for MmEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn to_c_string(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("{\"error\":\"null byte\"}").unwrap())
        .into_raw()
}

fn from_c_str<'a>(ptr: *const c_char) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

#[no_mangle]
pub extern "C" fn mm_engine_new() -> *mut MmEngine {
    Box::into_raw(Box::new(MmEngine::new()))
}

#[no_mangle]
pub extern "C" fn mm_engine_free(engine: *mut MmEngine) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine)) };
    }
}

#[no_mangle]
pub extern "C" fn mm_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) };
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_poll_json(engine: *mut MmEngine) -> *mut c_char {
    if engine.is_null() {
        return to_c_string("{}".to_string());
    }
    let eng = unsafe { &mut *engine };
    to_c_string(eng.poll_all_json())
}

#[no_mangle]
pub extern "C" fn mm_engine_poll_section_json(engine: *mut MmEngine, mask: u32) -> *mut c_char {
    if engine.is_null() {
        return to_c_string("{}".to_string());
    }
    let eng = unsafe { &mut *engine };
    to_c_string(eng.poll_section_json(mask))
}

#[no_mangle]
pub extern "C" fn mm_engine_inspect_process_json(_engine: *mut MmEngine, pid: i32) -> *mut c_char {
    match inspect_process(pid) {
        Ok(d) => to_c_string(detail_to_json(&d)),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_process_action(pid: i32, action: *const c_char) -> *mut c_char {
    let act = from_c_str(action);
    match perform_process_action(pid, act) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_set_nice(pid: i32, nice_val: i32) -> *mut c_char {
    match apply_nice(pid, nice_val) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_set_affinity(pid: i32, cores_csv: *const c_char) -> *mut c_char {
    let cores = from_c_str(cores_csv);
    match apply_affinity(pid, cores) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_set_cgroup_limit(
    pid: i32,
    memory_max_mb: u64,
    cpu_max_pct: u32,
) -> *mut c_char {
    match apply_cgroup_limit(pid, memory_max_mb, cpu_max_pct) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_list_services_json(scope: *const c_char) -> *mut c_char {
    let s = from_c_str(scope);
    to_c_string(services_to_json(&list_services(s)))
}

#[no_mangle]
pub extern "C" fn mm_engine_service_action(
    scope: *const c_char,
    unit: *const c_char,
    action: *const c_char,
) -> *mut c_char {
    let s = from_c_str(scope);
    let u = from_c_str(unit);
    let a = from_c_str(action);
    match service_action(s, u, a) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_service_logs_json(
    scope: *const c_char,
    unit: *const c_char,
    lines: u32,
) -> *mut c_char {
    let s = from_c_str(scope);
    let u = from_c_str(unit);
    to_c_string(logs_to_json(&service_logs(s, u, lines)))
}

#[no_mangle]
pub extern "C" fn mm_engine_boot_analyze_json() -> *mut c_char {
    to_c_string(boot_blame_to_json(&boot_analyze_blame()))
}

#[no_mangle]
pub extern "C" fn mm_engine_list_autostart_json() -> *mut c_char {
    to_c_string(autostart_to_json(&list_autostart()))
}

#[no_mangle]
pub extern "C" fn mm_engine_toggle_autostart(
    filename: *const c_char,
    enabled: i32,
) -> *mut c_char {
    let f = from_c_str(filename);
    match toggle_autostart(f, enabled != 0) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_list_containers_json() -> *mut c_char {
    to_c_string(containers_to_json(&list_containers()))
}

#[no_mangle]
pub extern "C" fn mm_engine_list_ports_json() -> *mut c_char {
    to_c_string(ports_to_json(&collect_open_ports()))
}

#[no_mangle]
pub extern "C" fn mm_engine_container_action(
    runtime: *const c_char,
    id: *const c_char,
    action: *const c_char,
) -> *mut c_char {
    let r = from_c_str(runtime);
    let i = from_c_str(id);
    let a = from_c_str(action);
    match container_action(r, i, a) {
        Ok(()) => to_c_string(action_result(true, "")),
        Err(e) => to_c_string(action_result(false, &e)),
    }
}

#[no_mangle]
pub extern "C" fn mm_engine_history_json(engine: *mut MmEngine) -> *mut c_char {
    if engine.is_null() {
        return to_c_string("[]".to_string());
    }
    let eng = unsafe { &*engine };
    to_c_string(eng.history.to_json())
}

#[no_mangle]
pub extern "C" fn mm_engine_diagnostic_markdown(engine: *mut MmEngine) -> *mut c_char {
    if engine.is_null() {
        return to_c_string(String::new());
    }
    let eng = unsafe { &mut *engine };
    to_c_string(eng.diagnostic_markdown())
}

#[no_mangle]
pub extern "C" fn mm_engine_about_pc_json() -> *mut c_char {
    to_c_string(about_pc_to_json(&collect_about_pc()))
}

#[no_mangle]
pub extern "C" fn mm_engine_system_logs_json(
    source: *const c_char,
    max_priority: u8,
    lines: u32,
) -> *mut c_char {
    let s = from_c_str(source);
    to_c_string(system_logs_to_json(&collect_system_logs(s, max_priority, lines)))
}
