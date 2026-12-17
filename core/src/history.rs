use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::{escape_json_str, fmt_f64};

#[derive(Clone, Debug)]
pub struct SpikeSample {
    pub timestamp_sec: u64,
    pub cpu_pct: f64,
    pub ram_pct: f64,
    pub top_cpu_proc: String,
    pub top_cpu_pct: f64,
    pub top_ram_proc: String,
    pub top_ram_mb: f64,
}

/// Circular ring buffer for Spike Catcher (default capacity: 1800 samples = 30 mins @ 1Hz).
pub struct SpikeHistory {
    buf: VecDeque<SpikeSample>,
    capacity: usize,
}

impl SpikeHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            buf: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, sample: SpikeSample) {
        if self.buf.len() >= self.capacity {
            self.buf.pop_front();
        }
        self.buf.push_back(sample);
    }

    pub fn now_epoch_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    pub fn to_json(&self) -> String {
        let items: Vec<String> = self
            .buf
            .iter()
            .map(|s| {
                format!(
                    "{{\"ts\":{},\"cpu_pct\":{},\"ram_pct\":{},\"top_cpu_proc\":{},\"top_cpu_pct\":{},\"top_ram_proc\":{},\"top_ram_mb\":{}}}",
                    s.timestamp_sec,
                    fmt_f64(s.cpu_pct),
                    fmt_f64(s.ram_pct),
                    escape_json_str(&s.top_cpu_proc),
                    fmt_f64(s.top_cpu_pct),
                    escape_json_str(&s.top_ram_proc),
                    fmt_f64(s.top_ram_mb)
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_evicts_oldest() {
        let mut h = SpikeHistory::new(2);
        for i in 1..=3 {
            h.push(SpikeSample {
                timestamp_sec: i,
                cpu_pct: i as f64,
                ram_pct: 10.0,
                top_cpu_proc: format!("p{i}"),
                top_cpu_pct: i as f64,
                top_ram_proc: "mem".to_string(),
                top_ram_mb: 100.0,
            });
        }
        let j = h.to_json();
        assert!(!j.contains("\"ts\":1"));
        assert!(j.contains("\"ts\":2"));
        assert!(j.contains("\"ts\":3"));
    }
}
