# pwatch: Terminal System Monitor

[![CI](https://github.com/AarontheGalaxy/pwatch/actions/workflows/ci.yml/badge.svg)](https://github.com/AarontheGalaxy/pwatch/actions/workflows/ci.yml)

pwatch is a high-performance, terminal-based system monitoring utility designed specifically for macOS and Linux. Built using Rust and the Ratatui framework, it provides an efficient and aesthetically pleasing interface for real-time tracking of hardware resources and process activity.

## Overview

The application presents system data through a multi-tabbed Terminal User Interface (TUI). Metric collection runs as a separate Tokio task from rendering, so the interface stays responsive at its own pace regardless of how long a collection cycle takes. The redraw loop waits on input with a 16 ms timeout, which puts its ceiling at roughly 60 redraws per second (see `App::run` in `src/app.rs`); the measured cost of running that loop is in [Performance Profile](#performance-profile).

## Key Features

### Multi-Dimensional Resource Tracking
The utility partitions system data into logical views for specialized analysis:
*   **System Overview:** A high-level dashboard displaying aggregate CPU load, memory utilization, disk status, and network throughput.
*   **Granular CPU Analysis:** Per-core utilization gauges, real-time frequency monitoring, and a 60-second rolling history chart for trend analysis.
*   **Memory and Swap Management:** Visual representation of physical RAM and swap space usage with detailed historical trendlines.
*   **Storage Monitoring:** Mount-point specific utilization bars with intelligent color-coding based on capacity thresholds.
*   **Network Diagnostics:** Live tracking of RX/TX rates accompanied by dual-line historical graphs.

### Advanced Process Management
The Process view offers a sophisticated interface for managing running applications:
*   **Dynamic Sorting:** Sort processes by CPU usage, memory footprint, process name, or PID.
*   **Real-time Filtering:** Isolate processes with `/`. The filter is a case-insensitive substring match on the process name, applied as you type (not fuzzy matching).
*   **State Persistence:** Maintains scroll position and sorting preferences across refresh cycles.

### Automation and Scripting
For headless environments or automated reporting, pwatch includes a snapshot mode:
*   **Snapshot Output:** Capture current system state to standard output in a human-readable format.
*   **JSON Integration:** Generate structured JSON snapshots for integration with external monitoring pipelines or logging systems.

## Technical Architecture

The pwatch engine is built on three core pillars:
1.  **Metric Collector (Back-end):** A dedicated Tokio task that interacts with the OS kernel via the `sysinfo` library. It operates on a configurable interval to populate a thread-safe, shared state.
2.  **Render Engine (Front-end):** Utilizing `ratatui` and `crossterm`, the UI performs surgical updates to the terminal buffer, minimizing artifacting and CPU overhead.
3.  **Shared State:** An `Arc<Mutex<SystemMetrics>>` architecture ensures thread safety and data consistency between the collection loop and the UI thread.

## Performance Profile

Measured, not estimated. Numbers are from one machine (see [method](#how-these-numbers-were-measured)) and will differ on yours.

*   **Memory footprint:** peak resident set size of **18.0 MB** over a 90-second run of the TUI at the default 1-second refresh. Snapshot mode (`--once`) peaks at **16.6 MB**.
*   **CPU cost:** **2.61 seconds of CPU time across 90 seconds of wall clock**, or about 2.9% of one core, with the redraw loop running the whole time.
*   **Redraw rate:** the loop's ceiling is ~60 redraws/second because it polls for input with a 16 ms timeout. The effective frame rate is not instrumented, so this is a documented upper bound rather than a measured one.
*   **Runtime dependencies:** the release binary is a single 1.4 MB executable that needs no Rust toolchain, no shared libraries of its own, and no configuration file. It is **not** a fully static binary: on macOS it links the system libraries `libSystem`, `libobjc`, `libiconv`, `CoreFoundation` and `IOKit`, all of which ship with the OS.

### How these numbers were measured

*   **Machine:** Apple Silicon (arm64), macOS 26.6, rustc 1.92.0, `cargo build --release` with the `[profile.release]` settings in `Cargo.toml`.
*   **TUI memory and CPU:** the binary was run under a pseudo-terminal (`script -q /dev/null ./target/release/pwatch`) and sampled every 15 seconds for 90 seconds with `ps -o rss=,cputime= -p <pid>`. Reported memory is the highest sample; RSS settled at ~18.0 MB rather than climbing.
*   **Snapshot memory:** `/usr/bin/time -l ./target/release/pwatch --once`, reading "maximum resident set size".
*   **Linkage:** `otool -L target/release/pwatch`.

Repeat them with:

```bash
cargo build --release
/usr/bin/time -l ./target/release/pwatch --once > /dev/null
otool -L target/release/pwatch          # macOS; use ldd on Linux
```

## Installation

### Prerequisites
*   Rust Toolchain (Cargo, rustc 1.70+)

### Building from Source
```bash
git clone https://github.com/AarontheGalaxy/pwatch
cd pwatch
cargo build --release
```

The resulting binary will be located at `target/release/pwatch`.

### System-wide Installation
```bash
cargo install --path .
```

## Command Line Interface

```text
Usage: pwatch [OPTIONS]

Options:
  -r, --refresh <MS>   Set metric collection interval in milliseconds [default: 1000]
  -t, --tab <N>        Define initial view (1:Overview, 2:CPU, 3:Mem, 4:Disk, 5:Net, 6:Proc) [default: 1]
      --once           Execute a single collection cycle and output snapshot to stdout
      --json           Output snapshot as structured JSON (requires --once)
  -h, --help           Display help information
  -V, --version        Display version information
```

## Interaction Model

| Category | Key | Description |
| :--- | :--- | :--- |
| **Navigation** | `1-6` | Direct tab selection |
| | `Tab` | Sequential tab rotation |
| | `q` / `Q` | Graceful termination |
| **Process View** | `j` / `Down` | Navigate down the process list |
| | `k` / `Up` | Navigate up the process list |
| | `/` | Activate real-time filtering |
| | `Esc` | Clear filter or exit filter mode |
| **Sorting** | `c` | Sort by CPU consumption |
| | `m` | Sort by Memory footprint |
| | `n` | Sort by Process name |
| | `p` | Sort by Process ID |

*Note: Pressing a sort key repeatedly toggles between ascending and descending order.*

## Development

```bash
cargo test                                  # 47 unit tests
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

CI runs all three plus a release build on `ubuntu-latest` and `macos-latest` for every push and pull request to `main`. Tests cover CLI argument parsing and rejection, the byte/percentage formatters, process sorting on all four columns in both directions, the `/` filter, the 60-sample history buffer, tab navigation and scroll bounds. There are no tests for the rendering code itself or for the `sysinfo` collection calls, which need a terminal and a live system respectively.

## License
Distributed under the MIT License. See [LICENSE](LICENSE) for more information.
