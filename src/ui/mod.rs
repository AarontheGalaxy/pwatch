mod cpu;
mod disk;
mod layout;
mod memory;
mod network;
mod process;

use ratatui::Frame;

use crate::app::{ProcessListState, Tab};
use crate::metrics::types::SystemMetrics;

pub fn render(
    frame: &mut Frame,
    tab: &Tab,
    metrics: &SystemMetrics,
    process_list: &mut ProcessListState,
    hostname: &str,
) {
    layout::render(frame, tab, metrics, process_list, hostname);
}
