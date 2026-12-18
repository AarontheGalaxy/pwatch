use ratatui::{
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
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

    let mut procs: Vec<&ProcessInfo> = metrics
        .processes
        .iter()
        .filter(|p| p.matches_filter(&state.filter))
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
                Cell::from(format_bytes(p.memory_bytes)).style(Style::default().fg(COLOR_TEXT)),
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

fn sort_processes(procs: &mut [&ProcessInfo], state: &ProcessListState) {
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
        if state.sort_ascending {
            ord
        } else {
            ord.reverse()
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_proc(pid: u32, name: &str, cpu: f32, mem: u64) -> ProcessInfo {
        ProcessInfo {
            pid,
            name: name.to_string(),
            cpu_usage: cpu,
            memory_bytes: mem,
            status: "Run".to_string(),
            user: "-".to_string(),
            command: String::new(),
        }
    }

    fn sample() -> Vec<ProcessInfo> {
        vec![
            make_proc(300, "alpha", 5.0, 300),
            make_proc(100, "gamma", 50.0, 100),
            make_proc(200, "beta", 0.5, 200),
        ]
    }

    /// Sorts a copy of `sample()` and returns the resulting process names.
    fn names_after_sort(col: SortColumn, ascending: bool) -> Vec<String> {
        let procs = sample();
        let mut refs: Vec<&ProcessInfo> = procs.iter().collect();
        let state = ProcessListState {
            sort_by: col,
            sort_ascending: ascending,
            ..Default::default()
        };
        sort_processes(&mut refs, &state);
        refs.iter().map(|p| p.name.clone()).collect()
    }

    #[test]
    fn sorts_by_cpu_descending_by_default() {
        assert_eq!(
            names_after_sort(SortColumn::Cpu, false),
            ["gamma", "alpha", "beta"]
        );
    }

    #[test]
    fn cpu_sort_reverses_when_ascending() {
        assert_eq!(
            names_after_sort(SortColumn::Cpu, true),
            ["beta", "alpha", "gamma"]
        );
    }

    #[test]
    fn sorts_by_memory() {
        assert_eq!(
            names_after_sort(SortColumn::Memory, true),
            ["gamma", "beta", "alpha"]
        );
        assert_eq!(
            names_after_sort(SortColumn::Memory, false),
            ["alpha", "beta", "gamma"]
        );
    }

    #[test]
    fn sorts_by_name_alphabetically() {
        assert_eq!(
            names_after_sort(SortColumn::Name, true),
            ["alpha", "beta", "gamma"]
        );
        assert_eq!(
            names_after_sort(SortColumn::Name, false),
            ["gamma", "beta", "alpha"]
        );
    }

    #[test]
    fn sorts_by_pid_numerically() {
        let procs = sample();
        let mut refs: Vec<&ProcessInfo> = procs.iter().collect();
        let state = ProcessListState {
            sort_by: SortColumn::Pid,
            sort_ascending: true,
            ..Default::default()
        };
        sort_processes(&mut refs, &state);
        assert_eq!(
            refs.iter().map(|p| p.pid).collect::<Vec<_>>(),
            [100, 200, 300]
        );
    }

    #[test]
    fn truncate_leaves_short_names_alone() {
        assert_eq!(truncate("pwatch", 20), "pwatch");
    }

    #[test]
    fn truncate_marks_cut_names_with_an_ellipsis_and_respects_the_width() {
        let out = truncate("com.apple.WebKit.Networking", 10);
        assert_eq!(out.chars().count(), 10);
        assert!(out.ends_with('…'), "got {out:?}");
    }

    #[test]
    fn truncate_cuts_on_character_boundaries_not_bytes() {
        // Multi-byte characters: slicing by byte index here would panic.
        let out = truncate("naïve-café-résumé-über-long", 8);
        assert_eq!(out.chars().count(), 8);
    }
}
