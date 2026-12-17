use std::thread;
use std::time::Duration;

use max_monitor_core::ffi::MmEngine;

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "snapshot".to_string());
    let mut engine = MmEngine::new();
    // Initial warmup poll so CPU/Net/Disk deltas are populated
    let _ = engine.poll_all_json();
    thread::sleep(Duration::from_millis(250));

    match arg.as_str() {
        "json" => {
            println!("{}", engine.poll_all_json());
        }
        "snapshot" | _ => {
            println!("{}", engine.diagnostic_markdown());
        }
    }
}
