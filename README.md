# pwatch: Advanced System Monitoring Utility

pwatch is a high-performance, terminal-based system monitoring utility designed specifically for macOS and Linux. Built using Rust and the Ratatui framework, it provides an efficient and aesthetically pleasing interface for real-time tracking of hardware resources and process activity.

## Overview

The application serves as a comprehensive replacement for standard system monitors, offering detailed insights through a multi-tabbed Terminal User Interface (TUI). By leveraging an asynchronous data collection engine powered by Tokio, pwatch ensures consistent rendering performance (approximating 60 FPS) without compromising the accuracy of system metrics.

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
*   **Real-time Filtering:** Instantly isolate specific processes using an integrated fuzzy-search filter.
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
*   **Memory Footprint:** Typically under 20MB of RAM during active monitoring.
*   **CPU Impact:** Minimal, thanks to the event-driven architecture and optimized collection cycles.
*   **Zero Dependencies:** Static binary output (in release mode) requires no external libraries on the host system.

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

## License
Distributed under the MIT License. See `LICENSE` for more information.
