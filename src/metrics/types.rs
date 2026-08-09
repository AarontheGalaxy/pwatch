use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub swap: SwapMetrics,
    pub disks: Vec<DiskMetrics>,
    pub network: NetworkMetrics,
    pub processes: Vec<ProcessInfo>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CpuMetrics {
    pub overall_usage: f32,
    pub per_core: Vec<f32>,
    pub history: VecDeque<f32>,
    pub core_count: usize,
    pub brand: String,
    pub frequency_mhz: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub history: VecDeque<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwapMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskMetrics {
    pub name: String,
    pub mount_point: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub file_system: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkMetrics {
    pub received_bytes_per_sec: u64,
    pub transmitted_bytes_per_sec: u64,
    pub total_received: u64,
    pub total_transmitted: u64,
    pub rx_history: VecDeque<u64>,
    pub tx_history: VecDeque<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_bytes: u64,
    pub status: String,
    pub user: String,
    pub command: String,
}

impl ProcessInfo {
    /// The one rule the `/` filter uses: case-insensitive substring match on the
    /// process name. An empty query matches every process.
    ///
    /// Lives here because both the process table and the scroll bounds check in
    /// `App` need it, and they must agree or scrolling walks off a filtered list.
    pub fn matches_filter(&self, query: &str) -> bool {
        query.is_empty()
            || self
                .name
                .to_ascii_lowercase()
                .contains(&query.to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc_named(name: &str) -> ProcessInfo {
        ProcessInfo {
            pid: 1,
            name: name.to_string(),
            cpu_usage: 0.0,
            memory_bytes: 0,
            status: "Run".to_string(),
            user: "-".to_string(),
            command: String::new(),
        }
    }

    #[test]
    fn empty_query_matches_everything() {
        assert!(proc_named("kernel_task").matches_filter(""));
    }

    #[test]
    fn matches_substring_not_just_prefix() {
        let p = proc_named("com.apple.WebKit.Networking");
        assert!(p.matches_filter("WebKit"));
        assert!(p.matches_filter("Networking"));
    }

    #[test]
    fn matching_ignores_case_on_both_sides() {
        let p = proc_named("Google Chrome Helper");
        assert!(p.matches_filter("chrome"));
        assert!(p.matches_filter("CHROME"));
    }

    #[test]
    fn non_matching_query_is_rejected() {
        assert!(!proc_named("kernel_task").matches_filter("firefox"));
    }

    #[test]
    fn filter_can_yield_no_results() {
        let procs = [proc_named("kernel_task"), proc_named("launchd")];
        let hits = procs.iter().filter(|p| p.matches_filter("zzz")).count();
        assert_eq!(hits, 0);
    }
}
