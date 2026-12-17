use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_ulong};

pub const SIGTERM: c_int = 15;
pub const SIGKILL: c_int = 9;
pub const SIGSTOP: c_int = 19;
pub const SIGCONT: c_int = 18;
pub const PRIO_PROCESS: c_int = 0;
pub const _SC_CLK_TCK: c_int = 2;
pub const _SC_PAGESIZE: c_int = 30;

#[repr(C)]
#[derive(Default)]
struct StatVfsRaw {
    f_bsize: c_ulong,
    f_frsize: c_ulong,
    f_blocks: u64,
    f_bfree: u64,
    f_bavail: u64,
    f_files: u64,
    f_ffree: u64,
    f_favail: u64,
    f_fsid: c_ulong,
    f_flag: c_ulong,
    f_namemax: c_ulong,
    __f_spare: [c_int; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CpuSetRaw {
    bits: [c_ulong; 16], // 1024 CPUs on x86_64/aarch64 Linux
}

extern "C" {
    fn kill(pid: c_int, sig: c_int) -> c_int;
    fn setpriority(which: c_int, who: u32, prio: c_int) -> c_int;
    fn sysconf(name: c_int) -> c_long;
    fn statvfs(path: *const c_char, buf: *mut StatVfsRaw) -> c_int;
    fn getuid() -> u32;
    fn sched_setaffinity(pid: c_int, cpusetsize: usize, mask: *const CpuSetRaw) -> c_int;
}

pub fn current_uid() -> u32 {
    unsafe { getuid() }
}

pub fn clock_ticks_per_sec() -> u64 {
    let v = unsafe { sysconf(_SC_CLK_TCK) };
    if v > 0 {
        v as u64
    } else {
        100
    }
}

pub fn page_size_bytes() -> u64 {
    let v = unsafe { sysconf(_SC_PAGESIZE) };
    if v > 0 {
        v as u64
    } else {
        4096
    }
}

pub fn send_signal(pid: i32, sig: c_int) -> Result<(), String> {
    if pid <= 1 {
        return Err("Refusing to signal PID <= 1".to_string());
    }
    let rc = unsafe { kill(pid as c_int, sig) };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!(
            "Failed to send signal {}: {}",
            sig,
            std::io::Error::last_os_error()
        ))
    }
}

pub fn set_process_nice(pid: i32, nice: i32) -> Result<(), String> {
    if pid <= 1 {
        return Err("Refusing to renice PID <= 1".to_string());
    }
    let clamped = nice.clamp(-20, 19);
    let rc = unsafe { setpriority(PRIO_PROCESS, pid as u32, clamped as c_int) };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!(
            "Failed to set nice: {}",
            std::io::Error::last_os_error()
        ))
    }
}

pub fn set_process_affinity(pid: i32, cores: &[usize]) -> Result<(), String> {
    if pid <= 1 {
        return Err("Refusing to set affinity on PID <= 1".to_string());
    }
    if cores.is_empty() {
        return Err("At least one CPU core must be selected".to_string());
    }
    let mut set = CpuSetRaw { bits: [0; 16] };
    let bits_per_word = std::mem::size_of::<c_ulong>() * 8;
    for &core in cores {
        let word = core / bits_per_word;
        let bit = core % bits_per_word;
        if word < set.bits.len() {
            set.bits[word] |= 1 << bit;
        }
    }
    let rc = unsafe {
        sched_setaffinity(
            pid as c_int,
            std::mem::size_of::<CpuSetRaw>(),
            &set as *const CpuSetRaw,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!(
            "Failed to set CPU affinity: {}",
            std::io::Error::last_os_error()
        ))
    }
}

pub fn stat_filesystem(path: &str) -> Option<(u64, u64, u64)> {
    let cpath = CString::new(path).ok()?;
    let mut raw = StatVfsRaw::default();
    let rc = unsafe { statvfs(cpath.as_ptr(), &mut raw as *mut StatVfsRaw) };
    if rc != 0 {
        return None;
    }
    let frsize = if raw.f_frsize > 0 {
        raw.f_frsize as u64
    } else {
        raw.f_bsize as u64
    };
    let total = raw.f_blocks.saturating_mul(frsize);
    let free = raw.f_bavail.saturating_mul(frsize);
    let used = total.saturating_sub(raw.f_bfree.saturating_mul(frsize));
    Some((total, used, free))
}
