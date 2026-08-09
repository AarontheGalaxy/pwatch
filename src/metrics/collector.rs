use chrono::Utc;
use std::sync::Arc;
use std::time::Instant;
use sysinfo::{Disks, Networks, System};
use tokio::sync::Mutex;
use tokio::time::Duration;

use crate::config::HISTORY_SIZE;
use crate::metrics::types::*;

pub async fn collect_metrics_loop(metrics: Arc<Mutex<SystemMetrics>>, refresh_ms: u64) {
    let mut sys = System::new_all();
    let mut networks = Networks::new_with_refreshed_list();
    let mut disks = Disks::new_with_refreshed_list();

    // Seed previous network bytes for rate calculation
    let mut prev_rx: u64 = networks.values().map(|d| d.total_received()).sum();
    let mut prev_tx: u64 = networks.values().map(|d| d.total_transmitted()).sum();

    let mut cpu_history: std::collections::VecDeque<f32> = std::collections::VecDeque::new();
    let mut mem_history: std::collections::VecDeque<f32> = std::collections::VecDeque::new();
    let mut rx_history: std::collections::VecDeque<u64> = std::collections::VecDeque::new();
    let mut tx_history: std::collections::VecDeque<u64> = std::collections::VecDeque::new();

    let mut last_tick = Instant::now();

    loop {
        sys.refresh_all();
        networks.refresh();
        disks.refresh();

        let cpu = collect_cpu(&sys, &mut cpu_history);
        let memory = collect_memory(&sys, &mut mem_history);
        let swap = collect_swap(&sys);
        let disk_list = collect_disks(&disks);

        let cur_rx: u64 = networks.values().map(|d| d.total_received()).sum();
        let cur_tx: u64 = networks.values().map(|d| d.total_transmitted()).sum();
        let elapsed_secs = last_tick.elapsed().as_secs_f64().max(0.001);
        last_tick = Instant::now();
        let rx_per_sec = ((cur_rx.saturating_sub(prev_rx)) as f64 / elapsed_secs) as u64;
        let tx_per_sec = ((cur_tx.saturating_sub(prev_tx)) as f64 / elapsed_secs) as u64;
        prev_rx = cur_rx;
        prev_tx = cur_tx;

        push_history(&mut rx_history, rx_per_sec);
        push_history(&mut tx_history, tx_per_sec);

        let network = NetworkMetrics {
            received_bytes_per_sec: rx_per_sec,
            transmitted_bytes_per_sec: tx_per_sec,
            total_received: cur_rx,
            total_transmitted: cur_tx,
            rx_history: rx_history.clone(),
            tx_history: tx_history.clone(),
        };

        let processes = collect_processes(&sys);

        let updated = SystemMetrics {
            cpu,
            memory,
            swap,
            disks: disk_list,
            network,
            processes,
            timestamp: Utc::now(),
        };

        let mut guard = metrics.lock().await;
        *guard = updated;

        tokio::time::sleep(Duration::from_millis(refresh_ms)).await;
    }
}

fn push_history<T: Clone>(history: &mut std::collections::VecDeque<T>, val: T) {
    if history.len() >= HISTORY_SIZE {
        history.pop_front();
    }
    history.push_back(val);
}

fn collect_cpu(sys: &System, history: &mut std::collections::VecDeque<f32>) -> CpuMetrics {
    let cpus = sys.cpus();
    let per_core: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
    let overall = if per_core.is_empty() {
        0.0
    } else {
        per_core.iter().sum::<f32>() / per_core.len() as f32
    };

    push_history(history, overall);

    let brand = cpus
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_default();
    let frequency_mhz = cpus.first().map(|c| c.frequency()).unwrap_or(0);

    CpuMetrics {
        overall_usage: overall,
        per_core,
        history: history.clone(),
        core_count: cpus.len(),
        brand,
        frequency_mhz,
    }
}

fn collect_memory(sys: &System, history: &mut std::collections::VecDeque<f32>) -> MemoryMetrics {
    let total = sys.total_memory();
    let used = sys.used_memory();
    let available = sys.available_memory();
    let percent = if total > 0 {
        used as f32 / total as f32 * 100.0
    } else {
        0.0
    };

    push_history(history, percent);

    MemoryMetrics {
        total_bytes: total,
        used_bytes: used,
        available_bytes: available,
        history: history.clone(),
    }
}

fn collect_swap(sys: &System) -> SwapMetrics {
    SwapMetrics {
        total_bytes: sys.total_swap(),
        used_bytes: sys.used_swap(),
    }
}

fn collect_disks(disks: &Disks) -> Vec<DiskMetrics> {
    disks
        .iter()
        .map(|d| DiskMetrics {
            name: d.name().to_string_lossy().to_string(),
            mount_point: d.mount_point().to_string_lossy().to_string(),
            total_bytes: d.total_space(),
            used_bytes: d.total_space().saturating_sub(d.available_space()),
            file_system: d.file_system().to_string_lossy().to_string(),
        })
        .collect()
}

fn collect_processes(sys: &System) -> Vec<ProcessInfo> {
    use crate::config::MAX_PROCESSES;

    let mut procs: Vec<ProcessInfo> = sys
        .processes()
        .iter()
        .map(|(pid, p)| ProcessInfo {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu_usage: p.cpu_usage(),
            memory_bytes: p.memory(),
            status: format!("{:?}", p.status()),
            user: p
                .user_id()
                .map(|u| u.to_string())
                .unwrap_or_else(|| "-".to_string()),
            command: p
                .cmd()
                .iter()
                .map(|s| s.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(" "),
        })
        .collect();

    procs.sort_by(|a, b| {
        b.cpu_usage
            .partial_cmp(&a.cpu_usage)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    procs.truncate(MAX_PROCESSES);
    procs
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn history_grows_until_it_reaches_capacity() {
        let mut h: VecDeque<u64> = VecDeque::new();
        for i in 0..HISTORY_SIZE {
            push_history(&mut h, i as u64);
        }
        assert_eq!(h.len(), HISTORY_SIZE);
        assert_eq!(*h.front().unwrap(), 0);
        assert_eq!(*h.back().unwrap(), HISTORY_SIZE as u64 - 1);
    }

    #[test]
    fn history_never_exceeds_capacity_and_evicts_the_oldest_sample() {
        let mut h: VecDeque<u64> = VecDeque::new();
        // One full window plus 10 more samples.
        for i in 0..(HISTORY_SIZE + 10) {
            push_history(&mut h, i as u64);
        }
        assert_eq!(h.len(), HISTORY_SIZE, "buffer must stay bounded");
        assert_eq!(*h.front().unwrap(), 10, "oldest 10 samples should be gone");
        assert_eq!(*h.back().unwrap(), (HISTORY_SIZE + 9) as u64);
    }

    #[test]
    fn history_holds_a_60_second_window_at_the_default_1s_refresh() {
        // The README advertises a 60-second rolling chart.
        assert_eq!(HISTORY_SIZE, 60);
    }
}
