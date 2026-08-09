mod app;
mod config;
mod metrics;
mod ui;

use std::io;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::sync::Mutex;

use app::{App, Tab};
use metrics::collector::collect_metrics_loop;
use metrics::types::SystemMetrics;

#[derive(Debug, Parser)]
#[command(
    name = "pwatch",
    version = "0.1.0",
    about = "Real-time terminal system monitor"
)]
struct Cli {
    /// Refresh interval in milliseconds (minimum: 10)
    #[arg(short, long, default_value = "1000")]
    refresh: Option<u64>,

    /// Starting tab (1-6)
    #[arg(short, long, default_value = "1", value_parser = clap::value_parser!(u8).range(1..=6))]
    tab: Option<u8>,

    /// Print a single snapshot and exit (no TUI)
    #[arg(long)]
    once: bool,

    /// Output as JSON (requires --once)
    #[arg(long, requires = "once")]
    json: bool,
}

/// The collector spins on a sleep of this length, so a tiny value burns CPU for
/// no extra detail. Anything under 10ms is clamped rather than rejected.
const MIN_REFRESH_MS: u64 = 10;

fn refresh_interval_ms(arg: Option<u64>) -> u64 {
    arg.unwrap_or(1000).max(MIN_REFRESH_MS)
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.once {
        return run_once(cli.json).await;
    }

    let metrics = Arc::new(Mutex::new(SystemMetrics::default()));

    let metrics_clone = Arc::clone(&metrics);
    let refresh_ms = refresh_interval_ms(cli.refresh);
    tokio::spawn(async move {
        collect_metrics_loop(metrics_clone, refresh_ms).await;
    });

    let start_tab = Tab::from_index(cli.tab.unwrap_or(1));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
        original_hook(panic);
    }));

    let mut app = App::new(metrics, start_tab);
    let result = app.run(&mut terminal).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

async fn run_once(as_json: bool) -> Result<()> {
    use sysinfo::{Disks, Networks, System};

    let mut sys = System::new_all();
    let mut networks = Networks::new_with_refreshed_list();
    let mut disks = Disks::new_with_refreshed_list();

    // First sample — baseline for CPU and network rate calculation
    sys.refresh_all();
    networks.refresh();
    let prev_rx: u64 = networks.values().map(|d| d.total_received()).sum();
    let prev_tx: u64 = networks.values().map(|d| d.total_transmitted()).sum();

    // Wait 500ms: enough for both meaningful CPU and network rate samples
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Second sample
    sys.refresh_all();
    networks.refresh();
    disks.refresh();

    let cur_rx: u64 = networks.values().map(|d| d.total_received()).sum();
    let cur_tx: u64 = networks.values().map(|d| d.total_transmitted()).sum();
    let rx_per_sec = ((cur_rx.saturating_sub(prev_rx)) as f64 / 0.5) as u64;
    let tx_per_sec = ((cur_tx.saturating_sub(prev_tx)) as f64 / 0.5) as u64;

    let cpus = sys.cpus();
    let per_core: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
    let overall = if per_core.is_empty() {
        0.0
    } else {
        per_core.iter().sum::<f32>() / per_core.len() as f32
    };

    let snapshot = SystemMetrics {
        cpu: metrics::types::CpuMetrics {
            overall_usage: overall,
            per_core,
            history: Default::default(),
            core_count: cpus.len(),
            brand: cpus
                .first()
                .map(|c| c.brand().to_string())
                .unwrap_or_default(),
            frequency_mhz: cpus.first().map(|c| c.frequency()).unwrap_or(0),
        },
        memory: metrics::types::MemoryMetrics {
            total_bytes: sys.total_memory(),
            used_bytes: sys.used_memory(),
            available_bytes: sys.available_memory(),
            history: Default::default(),
        },
        swap: metrics::types::SwapMetrics {
            total_bytes: sys.total_swap(),
            used_bytes: sys.used_swap(),
        },
        disks: disks
            .iter()
            .map(|d| metrics::types::DiskMetrics {
                name: d.name().to_string_lossy().to_string(),
                mount_point: d.mount_point().to_string_lossy().to_string(),
                total_bytes: d.total_space(),
                used_bytes: d.total_space().saturating_sub(d.available_space()),
                file_system: d.file_system().to_string_lossy().to_string(),
            })
            .collect(),
        network: metrics::types::NetworkMetrics {
            received_bytes_per_sec: rx_per_sec,
            transmitted_bytes_per_sec: tx_per_sec,
            total_received: cur_rx,
            total_transmitted: cur_tx,
            rx_history: Default::default(),
            tx_history: Default::default(),
        },
        processes: sys
            .processes()
            .iter()
            .map(|(pid, p)| metrics::types::ProcessInfo {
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
            .collect(),
        timestamp: chrono::Utc::now(),
    };

    if as_json {
        println!("{}", serde_json::to_string_pretty(&snapshot)?);
    } else {
        println!(
            "pwatch snapshot — {}",
            snapshot.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        );
        println!();
        println!(
            "CPU:     {:.1}%  ({} cores, {})",
            snapshot.cpu.overall_usage,
            snapshot.cpu.core_count,
            sanitize_for_terminal(&snapshot.cpu.brand),
        );
        println!(
            "Memory:  {}  /  {}",
            config::format_bytes(snapshot.memory.used_bytes),
            config::format_bytes(snapshot.memory.total_bytes),
        );
        println!(
            "Swap:    {}  /  {}",
            config::format_bytes(snapshot.swap.used_bytes),
            config::format_bytes(snapshot.swap.total_bytes),
        );
        println!();
        println!("Disks:");
        for d in &snapshot.disks {
            let pct = if d.total_bytes > 0 {
                d.used_bytes as f32 / d.total_bytes as f32 * 100.0
            } else {
                0.0
            };
            println!(
                "  {:30}  {:5.1}%  {}  /  {}  ({})",
                sanitize_for_terminal(&d.mount_point),
                pct,
                config::format_bytes(d.used_bytes),
                config::format_bytes(d.total_bytes),
                sanitize_for_terminal(&d.file_system),
            );
        }
        println!();
        println!("Network:");
        println!(
            "  Total RX: {}",
            config::format_bytes(snapshot.network.total_received)
        );
        println!(
            "  Total TX: {}",
            config::format_bytes(snapshot.network.total_transmitted)
        );
        println!();
        println!("Top processes by CPU:");
        let mut procs = snapshot.processes.clone();
        procs.sort_by(|a, b| {
            b.cpu_usage
                .partial_cmp(&a.cpu_usage)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for p in procs.iter().take(10) {
            println!(
                "  {:6}  {:25}  {:5.1}%  {}",
                p.pid,
                sanitize_for_terminal(&p.name),
                p.cpu_usage,
                config::format_bytes(p.memory_bytes)
            );
        }
    }

    Ok(())
}

fn sanitize_for_terminal(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("pwatch").chain(args.iter().copied()))
    }

    #[test]
    fn defaults_are_one_second_refresh_on_the_overview_tab() {
        let cli = parse(&[]).unwrap();
        assert_eq!(refresh_interval_ms(cli.refresh), 1000);
        assert_eq!(Tab::from_index(cli.tab.unwrap()), Tab::Overview);
        assert!(!cli.once);
        assert!(!cli.json);
    }

    #[test]
    fn refresh_accepts_short_and_long_form() {
        assert_eq!(
            refresh_interval_ms(parse(&["--refresh", "250"]).unwrap().refresh),
            250
        );
        assert_eq!(
            refresh_interval_ms(parse(&["-r", "250"]).unwrap().refresh),
            250
        );
    }

    #[test]
    fn refresh_below_the_floor_is_clamped_rather_than_spinning_the_cpu() {
        assert_eq!(refresh_interval_ms(Some(0)), MIN_REFRESH_MS);
        assert_eq!(refresh_interval_ms(Some(1)), MIN_REFRESH_MS);
        assert_eq!(refresh_interval_ms(Some(10)), 10);
        assert_eq!(refresh_interval_ms(Some(5000)), 5000);
    }

    #[test]
    fn non_numeric_refresh_is_rejected() {
        assert!(parse(&["--refresh", "fast"]).is_err());
        assert!(parse(&["--refresh", "-5"]).is_err());
    }

    #[test]
    fn tab_accepts_every_documented_value() {
        for n in 1..=6u8 {
            let cli = parse(&["--tab", &n.to_string()]).unwrap();
            assert_eq!(cli.tab, Some(n));
        }
    }

    #[test]
    fn tab_outside_one_to_six_is_rejected_at_the_boundary() {
        assert!(parse(&["--tab", "0"]).is_err());
        assert!(parse(&["--tab", "7"]).is_err());
        assert!(parse(&["--tab", "99"]).is_err());
    }

    #[test]
    fn json_without_once_is_rejected() {
        // The README documents --json as "requires --once"; enforce it rather
        // than silently ignoring the flag.
        let err = parse(&["--json"]).unwrap_err();
        assert_eq!(
            err.kind(),
            clap::error::ErrorKind::MissingRequiredArgument,
            "{err}"
        );
    }

    #[test]
    fn json_with_once_is_accepted() {
        let cli = parse(&["--once", "--json"]).unwrap();
        assert!(cli.once && cli.json);
    }

    #[test]
    fn once_alone_is_accepted() {
        let cli = parse(&["--once"]).unwrap();
        assert!(cli.once && !cli.json);
    }

    #[test]
    fn unknown_flags_are_rejected() {
        assert!(parse(&["--turbo"]).is_err());
    }

    #[test]
    fn sanitize_strips_control_characters_but_keeps_tabs() {
        // Process names come from the OS and are printed straight to a terminal,
        // so escape sequences must not survive.
        assert_eq!(sanitize_for_terminal("ok\u{1b}[31mred"), "ok[31mred");
        assert_eq!(sanitize_for_terminal("a\tb"), "a\tb");
        assert_eq!(sanitize_for_terminal("a\nb\rc"), "abc");
    }
}
