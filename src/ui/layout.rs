use chrono::Local;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::{ProcessListState, Tab};
use crate::config::*;
use crate::metrics::types::SystemMetrics;

use super::{cpu, disk, memory, network, process};

pub fn render(
    frame: &mut Frame,
    tab: &Tab,
    metrics: &SystemMetrics,
    process_list: &mut ProcessListState,
    hostname: &str,
) {
    let area = frame.area();

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(area);

    render_title_bar(frame, chunks[0], hostname);
    render_tab_bar(frame, chunks[1], tab);
    render_content(frame, chunks[2], tab, metrics, process_list);
    render_help_bar(frame, chunks[3], process_list);
}

fn render_title_bar(frame: &mut Frame, area: Rect, hostname: &str) {
    let left_str = " pwatch  v0.1.0";
    let right_str = format!("{}  ", Local::now().format("%Y-%m-%d %H:%M:%S"));

    let width = area.width as usize;
    let center_width = width.saturating_sub(left_str.len() + right_str.len());
    let center_str = format!("{:^width$}", hostname, width = center_width);

    let title = Line::from(vec![
        Span::styled(
            left_str,
            Style::default()
                .fg(COLOR_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(center_str, Style::default().fg(COLOR_MUTED)),
        Span::styled(right_str, Style::default().fg(COLOR_MUTED)),
    ]);

    frame.render_widget(
        Paragraph::new(title).style(Style::default().bg(COLOR_SURFACE)),
        area,
    );
}

fn render_tab_bar(frame: &mut Frame, area: Rect, active: &Tab) {
    let tabs = [
        (Tab::Overview, "1", "Overview"),
        (Tab::Cpu, "2", "CPU"),
        (Tab::Memory, "3", "Memory"),
        (Tab::Disk, "4", "Disk"),
        (Tab::Network, "5", "Net"),
        (Tab::Process, "6", "Proc"),
    ];

    let mut spans = vec![Span::raw(" ")];
    for (t, num, name) in &tabs {
        let is_active = active == t;
        let style = if is_active {
            Style::default()
                .fg(COLOR_ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(COLOR_MUTED)
        };
        spans.push(Span::styled(format!("[{}] {}  ", num, name), style));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(COLOR_BG)),
        area,
    );
}

fn render_content(
    frame: &mut Frame,
    area: Rect,
    tab: &Tab,
    metrics: &SystemMetrics,
    process_list: &mut ProcessListState,
) {
    match tab {
        Tab::Overview => render_overview(frame, area, metrics),
        Tab::Cpu => cpu::render(frame, area, metrics),
        Tab::Memory => memory::render(frame, area, metrics),
        Tab::Disk => disk::render(frame, area, metrics),
        Tab::Network => network::render(frame, area, metrics),
        Tab::Process => process::render(frame, area, metrics, process_list),
    }
}

fn render_overview(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let rows =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).split(area);

    let top =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[0]);

    let bottom =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[1]);

    cpu::render_overview(frame, top[0], metrics);
    memory::render_overview(frame, top[1], metrics);
    disk::render_overview(frame, bottom[0], metrics);
    network::render_overview(frame, bottom[1], metrics);
}

fn render_help_bar(frame: &mut Frame, area: Rect, process_list: &ProcessListState) {
    let text = if process_list.filter_mode {
        format!(
            " q Quit  Tab Next  j/k Scroll  Esc Exit filter  / filter: \"{}\"",
            process_list.filter
        )
    } else {
        " q Quit  Tab Next  j/k Scroll  / Filter  c/m/n/p Sort".to_string()
    };

    frame.render_widget(
        Paragraph::new(text).style(Style::default().fg(COLOR_MUTED).bg(COLOR_SURFACE)),
        area,
    );
}
