use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph},
};

use crate::config::*;
use crate::metrics::types::SystemMetrics;

pub fn render_overview(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Network ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = vec![
        Line::from(vec![
            Span::styled("↓ ", Style::default().fg(COLOR_ACCENT)),
            Span::styled(
                format!("{}/s", format_bytes(metrics.network.received_bytes_per_sec)),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("↑ ", Style::default().fg(COLOR_SUCCESS)),
            Span::styled(
                format!("{}/s", format_bytes(metrics.network.transmitted_bytes_per_sec)),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("Total ↓  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format_bytes(metrics.network.total_received),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("Total ↑  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format_bytes(metrics.network.total_transmitted),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
    ];

    frame.render_widget(Paragraph::new(lines), inner);
}

pub fn render(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let cols = Layout::horizontal([
        Constraint::Length(28),
        Constraint::Min(0),
    ])
    .split(area);

    render_stats(frame, cols[0], metrics);
    render_chart(frame, cols[1], metrics);
}

fn render_stats(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Live ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = vec![
        Line::from(vec![
            Span::styled("Download  ↓  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format!("{}/s", format_bytes(metrics.network.received_bytes_per_sec)),
                Style::default().fg(COLOR_ACCENT),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Upload    ↑  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format!("{}/s", format_bytes(metrics.network.transmitted_bytes_per_sec)),
                Style::default().fg(COLOR_SUCCESS),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Total ↓  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format_bytes(metrics.network.total_received),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("Total ↑  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format_bytes(metrics.network.total_transmitted),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
    ];

    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_chart(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Network History (60s) ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let rx_data: Vec<(f64, f64)> = metrics
        .network
        .rx_history
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let tx_data: Vec<(f64, f64)> = metrics
        .network
        .tx_history
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let max_val = rx_data
        .iter()
        .chain(tx_data.iter())
        .map(|(_, v)| *v as u64)
        .max()
        .unwrap_or(1)
        .max(1);

    let history_len = metrics.network.rx_history.len().max(metrics.network.tx_history.len());
    let x_max = (history_len.max(1) - 1) as f64;

    let datasets = vec![
        Dataset::default()
            .name("↓ RX")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(COLOR_ACCENT))
            .data(&rx_data),
        Dataset::default()
            .name("↑ TX")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(COLOR_SUCCESS))
            .data(&tx_data),
    ];

    let chart = Chart::new(datasets)
        .block(block)
        .x_axis(
            Axis::default()
                .style(Style::default().fg(COLOR_MUTED))
                .bounds([0.0, x_max]),
        )
        .y_axis(
            Axis::default()
                .style(Style::default().fg(COLOR_MUTED))
                .bounds([0.0, max_val as f64])
                .labels(vec![
                    Span::styled("0", Style::default().fg(COLOR_MUTED)),
                    Span::styled(
                        format_bytes(max_val / 2),
                        Style::default().fg(COLOR_MUTED),
                    ),
                    Span::styled(
                        format_bytes(max_val),
                        Style::default().fg(COLOR_MUTED),
                    ),
                ]),
        );

    frame.render_widget(chart, area);
}
