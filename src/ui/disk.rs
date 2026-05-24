use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::config::*;
use crate::metrics::types::SystemMetrics;

pub fn render_overview(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Disk ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if metrics.disks.is_empty() {
        frame.render_widget(
            Paragraph::new("No disks detected").style(Style::default().fg(COLOR_MUTED)),
            inner,
        );
        return;
    }

    let visible = (inner.height as usize).min(metrics.disks.len());
    let constraints: Vec<Constraint> = (0..visible).map(|_| Constraint::Length(1)).collect();
    if constraints.is_empty() {
        return;
    }
    let rows = Layout::vertical(constraints).split(inner);

    for (disk, row) in metrics.disks.iter().take(visible).zip(rows.iter()) {
        render_disk_row(frame, *row, disk, true);
    }
}

pub fn render(frame: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let block = Block::default()
        .title(Span::styled(
            " Disks ",
            Style::default().fg(COLOR_TEXT).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(COLOR_BORDER));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if metrics.disks.is_empty() {
        frame.render_widget(
            Paragraph::new("No disks detected").style(Style::default().fg(COLOR_MUTED)),
            inner,
        );
        return;
    }

    let constraints: Vec<Constraint> = metrics
        .disks
        .iter()
        .map(|_| Constraint::Length(2))
        .collect();
    let rows = Layout::vertical(constraints).split(inner);

    for (disk, row) in metrics.disks.iter().zip(rows.iter()) {
        let sub = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(*row);

        let label = format!(
            "  {}  ({})  {} / {}   {}",
            disk.mount_point,
            disk.file_system,
            format_bytes(disk.used_bytes),
            format_bytes(disk.total_bytes),
            disk.name,
        );
        frame.render_widget(
            Paragraph::new(label).style(Style::default().fg(COLOR_MUTED)),
            sub[0],
        );

        render_disk_row(frame, sub[1], disk, false);
    }
}

fn disk_percent(disk: &crate::metrics::types::DiskMetrics) -> f32 {
    if disk.total_bytes == 0 {
        return 0.0;
    }
    disk.used_bytes as f32 / disk.total_bytes as f32 * 100.0
}

fn disk_color(percent: f32) -> ratatui::style::Color {
    match percent as u32 {
        0..=75 => COLOR_SUCCESS,
        76..=90 => COLOR_WARNING,
        _ => COLOR_DANGER,
    }
}

fn render_disk_row(
    frame: &mut Frame,
    area: Rect,
    disk: &crate::metrics::types::DiskMetrics,
    short: bool,
) {
    let percent = disk_percent(disk);
    let color = disk_color(percent);

    let label = if short {
        format!(
            "{} {}",
            disk.mount_point,
            format_percent(percent),
        )
    } else {
        format_percent(percent)
    };

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .percent(percent.min(100.0) as u16)
        .label(label);
    frame.render_widget(gauge, area);
}
