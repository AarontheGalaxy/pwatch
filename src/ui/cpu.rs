use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, Gauge, GraphType, Paragraph, Sparkline},
};

use crate::config::*;
use crate::metrics::types::SystemMetrics;

pub fn render_overview(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " CPU ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(inner);

    let percent = metrics.cpu.overall_usage;
    let color = usage_color(percent);

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .percent(percent.min(100.0) as u16)
        .label(format_percent(percent));
    frame.render_widget(gauge, chunks[0]);

    let data: Vec<u64> = metrics.cpu.history.iter().map(|v| *v as u64).collect();
    let sparkline = Sparkline::default()
        .data(&data)
        .style(Style::default().fg(color));
    frame.render_widget(sparkline, chunks[1]);

    let info = format!(
        "{} · {} cores · {} MHz",
        if metrics.cpu.brand.is_empty() { "Unknown" } else { &metrics.cpu.brand },
        metrics.cpu.core_count,
        metrics.cpu.frequency_mhz,
    );
    frame.render_widget(
        Paragraph::new(info).style(Style::default().fg(COLOR_MUTED)),
        chunks[2],
    );
}

pub fn render(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let cols = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(30),
    ])
    .split(area);

    render_cpu_main(frame, cols[0], metrics);
    render_cpu_info(frame, cols[1], metrics);
}

fn render_cpu_main(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let chunks = Layout::vertical([
        Constraint::Length(12),
        Constraint::Min(0),
    ])
    .split(area);

    render_cpu_chart(frame, chunks[0], metrics);
    render_core_gauges(frame, chunks[1], metrics);
}

fn render_cpu_chart(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " CPU Usage (60s) ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let history_len = metrics.cpu.history.len();
    let data: Vec<(f64, f64)> = metrics
        .cpu
        .history
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let color = usage_color(metrics.cpu.overall_usage);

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

fn render_core_gauges(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Per-Core Usage ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let cores = &metrics.cpu.per_core;
    if cores.is_empty() {
        return;
    }

    let two_col = inner.width >= 80;
    let per_col = if two_col {
        (cores.len() + 1) / 2
    } else {
        cores.len()
    };

    if two_col {
        let cols = Layout::horizontal([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(inner);

        render_core_column(frame, cols[0], cores, 0, per_col);
        render_core_column(frame, cols[1], cores, per_col, cores.len());
    } else {
        render_core_column(frame, inner, cores, 0, cores.len());
    }
}

fn render_core_column(
    frame: &mut Frame,
    area: Rect,
    cores: &[f32],
    start: usize,
    end: usize,
) {
    let slice = &cores[start..end.min(cores.len())];
    let constraints: Vec<Constraint> = slice.iter().map(|_| Constraint::Length(1)).collect();
    if constraints.is_empty() {
        return;
    }
    let rows = Layout::vertical(constraints).split(area);

    for (i, (&usage, row)) in slice.iter().zip(rows.iter()).enumerate() {
        let color = usage_color(usage);
        let label = format!("CPU {:2}", start + i);
        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(color))
            .percent(usage.min(100.0) as u16)
            .label(format!("{} {}", label, format_percent(usage)));
        frame.render_widget(gauge, *row);
    }
}

fn render_cpu_info(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Info ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let brand = if metrics.cpu.brand.is_empty() {
        "Unknown".to_string()
    } else {
        metrics.cpu.brand.clone()
    };

    let lines = vec![
        Line::from(vec![
            Span::styled("Model  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(&brand, Style::default().fg(COLOR_TEXT)),
        ]),
        Line::from(vec![
            Span::styled("Cores  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                metrics.cpu.core_count.to_string(),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("Freq   ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format!("{:.2} GHz", metrics.cpu.frequency_mhz as f64 / 1000.0),
                Style::default().fg(COLOR_TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("Usage  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(
                format_percent(metrics.cpu.overall_usage),
                Style::default().fg(usage_color(metrics.cpu.overall_usage)),
            ),
        ]),
    ];

    frame.render_widget(Paragraph::new(lines), inner);
}
