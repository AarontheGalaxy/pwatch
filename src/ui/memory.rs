use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    symbols,
    text::Span,
    widgets::{Axis, Block, Borders, Chart, Dataset, Gauge, GraphType, Paragraph, Sparkline},
    Frame,
};

use crate::config::*;
use crate::metrics::types::SystemMetrics;

pub fn render_overview(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Memory ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let percent = mem_percent(metrics);
    let color = usage_color(percent);

    let chunks = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(inner);

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .percent(percent.min(100.0) as u16)
        .label(format_percent(percent));
    frame.render_widget(gauge, chunks[0]);

    let data: Vec<u64> = metrics.memory.history.iter().map(|v| *v as u64).collect();
    let sparkline = Sparkline::default()
        .data(&data)
        .style(Style::default().fg(color));
    frame.render_widget(sparkline, chunks[1]);

    let info = format!(
        "{} / {} used",
        format_bytes(metrics.memory.used_bytes),
        format_bytes(metrics.memory.total_bytes),
    );
    frame.render_widget(
        Paragraph::new(info).style(Style::default().fg(COLOR_MUTED)),
        chunks[2],
    );
}

pub fn render(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let chunks = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(4),
        Constraint::Min(0),
    ])
    .split(area);

    render_ram_gauge(frame, chunks[0], metrics);
    render_swap_gauge(frame, chunks[1], metrics);
    render_memory_chart(frame, chunks[2], metrics);
}

fn render_ram_gauge(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " RAM ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let percent = mem_percent(metrics);
    let color = usage_color(percent);
    let label = format!(
        "{}  {}  /  {}",
        format_percent(percent),
        format_bytes(metrics.memory.used_bytes),
        format_bytes(metrics.memory.total_bytes),
    );

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .percent(percent.min(100.0) as u16)
        .label(label);
    frame.render_widget(gauge, inner);
}

fn render_swap_gauge(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Swap ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if metrics.swap.total_bytes == 0 || metrics.swap.used_bytes == 0 {
        frame.render_widget(
            Paragraph::new("Swap not in use").style(Style::default().fg(COLOR_MUTED)),
            inner,
        );
        return;
    }

    let percent = metrics.swap.used_bytes as f32 / metrics.swap.total_bytes as f32 * 100.0;
    let color = usage_color(percent);
    let label = format!(
        "{}  {}  /  {}",
        format_percent(percent),
        format_bytes(metrics.swap.used_bytes),
        format_bytes(metrics.swap.total_bytes),
    );

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .percent(percent.min(100.0) as u16)
        .label(label);
    frame.render_widget(gauge, inner);
}

fn render_memory_chart(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Memory Usage (60s) ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let history_len = metrics.memory.history.len();
    let data: Vec<(f64, f64)> = metrics
        .memory
        .history
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let color = usage_color(mem_percent(metrics));

    let datasets = vec![Dataset::default()
        .marker(symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(color))
        .data(&data)];

    let x_max = (history_len.max(1) - 1) as f64;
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
                .bounds([0.0, 100.0])
                .labels(vec![
                    Span::styled("0%", Style::default().fg(COLOR_MUTED)),
                    Span::styled("50%", Style::default().fg(COLOR_MUTED)),
                    Span::styled("100%", Style::default().fg(COLOR_MUTED)),
                ]),
        );

    frame.render_widget(chart, area);
}

fn mem_percent(metrics: &SystemMetrics) -> f32 {
    if metrics.memory.total_bytes == 0 {
        return 0.0;
    }
    metrics.memory.used_bytes as f32 / metrics.memory.total_bytes as f32 * 100.0
}
