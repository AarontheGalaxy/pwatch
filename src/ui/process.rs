use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
};

use crate::app::{ProcessListState, SortColumn};
use crate::config::*;
use crate::metrics::types::{ProcessInfo, SystemMetrics};

pub fn render(
    frame: &mut Frame,
    area: Rect,
    metrics: &SystemMetrics,
    state: &mut ProcessListState,
) {
    let block = Block::default()
        .title(Span::styled(
            " Processes ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let filter_lower = state.filter.to_ascii_lowercase();

    let mut procs: Vec<&ProcessInfo> = metrics
        .processes
        .iter()
        .filter(|p| {
            filter_lower.is_empty()
                || p.name.to_ascii_lowercase().contains(&filter_lower)
        })
        .collect();

    sort_processes(&mut procs, state);

    let header_cells = ["PID", "NAME", "CPU%", "MEMORY", "STATUS", "USER"]
        .iter()
        .map(|h| {
            Cell::from(*h).style(
                Style::default()
                    .fg(COLOR_ACCENT)
                    .add_modifier(Modifier::BOLD),
            )
        });

    let header = Row::new(header_cells).height(1).bottom_margin(0);

    let rows: Vec<Row> = procs
        .iter()
        .map(|p| {
            let cells = vec![
                Cell::from(p.pid.to_string()).style(Style::default().fg(COLOR_MUTED)),
                Cell::from(truncate(&p.name, 20)).style(Style::default().fg(COLOR_TEXT)),
                Cell::from(format!("{:.1}", p.cpu_usage))
                    .style(Style::default().fg(usage_color(p.cpu_usage))),
                Cell::from(format_bytes(p.memory_bytes))
                    .style(Style::default().fg(COLOR_TEXT)),
                Cell::from(truncate(&p.status, 10)).style(Style::default().fg(COLOR_MUTED)),
                Cell::from(truncate(&p.user, 10)).style(Style::default().fg(COLOR_MUTED)),
            ];
            Row::new(cells).height(1)
        })
        .collect();

    let widths = [
        Constraint::Length(7),
        Constraint::Length(22),
        Constraint::Length(7),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Min(8),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(Style::default().bg(COLOR_SURFACE))
        .column_spacing(1);

    frame.render_stateful_widget(table, inner, &mut state.table_state);
}

fn sort_processes<'a>(procs: &mut Vec<&'a ProcessInfo>, state: &ProcessListState) {
    procs.sort_by(|a, b| {
        let ord = match state.sort_by {
            SortColumn::Cpu => a
                .cpu_usage
                .partial_cmp(&b.cpu_usage)
                .unwrap_or(std::cmp::Ordering::Equal),
            SortColumn::Memory => a.memory_bytes.cmp(&b.memory_bytes),
            SortColumn::Name => a.name.cmp(&b.name),
            SortColumn::Pid => a.pid.cmp(&b.pid),
        };
        if state.sort_ascending { ord } else { ord.reverse() }
    });
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let byte_idx = s
            .char_indices()
            .nth(max.saturating_sub(1))
            .map(|(i, _)| i)
            .unwrap_or(s.len());
        format!("{}…", &s[..byte_idx])
    }
}
