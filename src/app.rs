use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::backend::Backend;
use ratatui::widgets::TableState;
use ratatui::Terminal;
use std::sync::Arc;
use sysinfo::System;
use tokio::sync::Mutex;
use tokio::time::Duration;

use crate::metrics::types::SystemMetrics;
use crate::ui;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Tab {
    Overview,
    Cpu,
    Memory,
    Disk,
    Network,
    Process,
}

impl Tab {
    fn next(self) -> Tab {
        match self {
            Tab::Overview => Tab::Cpu,
            Tab::Cpu => Tab::Memory,
            Tab::Memory => Tab::Disk,
            Tab::Disk => Tab::Network,
            Tab::Network => Tab::Process,
            Tab::Process => Tab::Overview,
        }
    }

    /// Maps the `--tab N` argument (1-6) onto a tab. Out-of-range values are
    /// rejected by clap before they reach here, so anything else falls back to
    /// the overview rather than panicking.
    pub fn from_index(n: u8) -> Tab {
        match n {
            2 => Tab::Cpu,
            3 => Tab::Memory,
            4 => Tab::Disk,
            5 => Tab::Network,
            6 => Tab::Process,
            _ => Tab::Overview,
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum SortColumn {
    Pid,
    Name,
    Cpu,
    Memory,
}

#[allow(dead_code)]
pub struct ProcessListState {
    pub scroll_offset: usize,
    pub selected: Option<usize>,
    pub sort_by: SortColumn,
    pub sort_ascending: bool,
    pub filter: String,
    pub filter_mode: bool,
    pub table_state: TableState,
}

impl ProcessListState {
    /// Selecting the column that is already active flips the direction,
    /// selecting a new column starts descending. Either way the view jumps back
    /// to the top, otherwise the cursor keeps an index into the old order.
    pub fn apply_sort(&mut self, col: SortColumn) {
        if self.sort_by == col {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_by = col;
            self.sort_ascending = false;
        }
        self.scroll_offset = 0;
        self.table_state.select(Some(0));
    }
}

impl Default for ProcessListState {
    fn default() -> Self {
        Self {
            scroll_offset: 0,
            selected: None,
            sort_by: SortColumn::Cpu,
            sort_ascending: false,
            filter: String::new(),
            filter_mode: false,
            table_state: TableState::default(),
        }
    }
}

pub struct App {
    pub metrics: Arc<Mutex<SystemMetrics>>,
    pub active_tab: Tab,
    pub process_list: ProcessListState,
    pub should_quit: bool,
    pub hostname: String,
}

impl App {
    pub fn new(metrics: Arc<Mutex<SystemMetrics>>, start_tab: Tab) -> Self {
        Self {
            metrics,
            active_tab: start_tab,
            process_list: ProcessListState::default(),
            should_quit: false,
            hostname: System::host_name().unwrap_or_else(|| "unknown".to_string()),
        }
    }

    pub async fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> anyhow::Result<()> {
        loop {
            let metrics = {
                let guard = self.metrics.lock().await;
                guard.clone()
            };

            terminal.draw(|frame| {
                ui::render(
                    frame,
                    &self.active_tab,
                    &metrics,
                    &mut self.process_list,
                    &self.hostname,
                );
            })?;

            if event::poll(Duration::from_millis(16))? {
                if let Event::Key(key) = event::read()? {
                    self.handle_key(key, &metrics);
                }
            }

            if self.should_quit {
                break;
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent, metrics: &SystemMetrics) {
        if self.process_list.filter_mode {
            match key.code {
                KeyCode::Esc => {
                    self.process_list.filter_mode = false;
                    self.process_list.filter.clear();
                    self.process_list.scroll_offset = 0;
                    self.process_list.table_state.select(Some(0));
                }
                KeyCode::Enter => self.exit_filter_mode(),
                KeyCode::Backspace => {
                    self.process_list.filter.pop();
                    self.process_list.scroll_offset = 0;
                    self.process_list.table_state.select(Some(0));
                }
                KeyCode::Char(c) => {
                    self.process_list.filter.push(c);
                    self.process_list.scroll_offset = 0;
                    self.process_list.table_state.select(Some(0));
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Char('1') => self.active_tab = Tab::Overview,
            KeyCode::Char('2') => self.active_tab = Tab::Cpu,
            KeyCode::Char('3') => self.active_tab = Tab::Memory,
            KeyCode::Char('4') => self.active_tab = Tab::Disk,
            KeyCode::Char('5') => self.active_tab = Tab::Network,
            KeyCode::Char('6') => self.active_tab = Tab::Process,
            KeyCode::Tab => self.active_tab = self.active_tab.next(),
            KeyCode::Up | KeyCode::Char('k') => self.scroll_up(),
            KeyCode::Down | KeyCode::Char('j') => self.scroll_down(metrics),
            KeyCode::Char('c') => self.sort_processes(SortColumn::Cpu),
            KeyCode::Char('m') => self.sort_processes(SortColumn::Memory),
            KeyCode::Char('n') => self.sort_processes(SortColumn::Name),
            KeyCode::Char('p') => self.sort_processes(SortColumn::Pid),
            KeyCode::Char('/') => self.enter_filter_mode(),
            KeyCode::Esc => self.exit_filter_mode(),
            _ => {}
        }
    }

    fn scroll_up(&mut self) {
        if self.process_list.scroll_offset > 0 {
            self.process_list.scroll_offset -= 1;
            self.process_list
                .table_state
                .select(Some(self.process_list.scroll_offset));
        }
    }

    fn scroll_down(&mut self, metrics: &SystemMetrics) {
        let filtered_count = metrics
            .processes
            .iter()
            .filter(|p| p.matches_filter(&self.process_list.filter))
            .count();
        if self.process_list.scroll_offset + 1 < filtered_count {
            self.process_list.scroll_offset += 1;
            self.process_list
                .table_state
                .select(Some(self.process_list.scroll_offset));
        }
    }

    fn sort_processes(&mut self, col: SortColumn) {
        self.process_list.apply_sort(col);
    }

    fn enter_filter_mode(&mut self) {
        self.process_list.filter_mode = true;
        self.active_tab = Tab::Process;
    }

    fn exit_filter_mode(&mut self) {
        self.process_list.filter_mode = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::types::ProcessInfo;

    fn app_with(processes: Vec<ProcessInfo>) -> App {
        let metrics = SystemMetrics {
            processes,
            ..Default::default()
        };
        App::new(Arc::new(Mutex::new(metrics)), Tab::Overview)
    }

    fn proc_named(name: &str) -> ProcessInfo {
        ProcessInfo {
            pid: 1,
            name: name.to_string(),
            cpu_usage: 0.0,
            memory_bytes: 0,
            status: "Run".to_string(),
            user: "-".to_string(),
            command: String::new(),
        }
    }

    fn press(app: &mut App, code: KeyCode) {
        let metrics = {
            let guard = app.metrics.blocking_lock();
            guard.clone()
        };
        app.handle_key(KeyEvent::from(code), &metrics);
    }

    #[test]
    fn number_keys_select_tabs_directly() {
        let mut app = app_with(vec![]);
        press(&mut app, KeyCode::Char('4'));
        assert_eq!(app.active_tab, Tab::Disk);
        press(&mut app, KeyCode::Char('1'));
        assert_eq!(app.active_tab, Tab::Overview);
    }

    #[test]
    fn tab_key_wraps_around_from_the_last_view() {
        let mut app = app_with(vec![]);
        app.active_tab = Tab::Process;
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.active_tab, Tab::Overview);
    }

    #[test]
    fn tab_key_visits_all_six_views_in_order() {
        let mut app = app_with(vec![]);
        let seen: Vec<Tab> = (0..6)
            .map(|_| {
                press(&mut app, KeyCode::Tab);
                app.active_tab
            })
            .collect();
        assert_eq!(
            seen,
            vec![
                Tab::Cpu,
                Tab::Memory,
                Tab::Disk,
                Tab::Network,
                Tab::Process,
                Tab::Overview
            ]
        );
    }

    #[test]
    fn from_index_maps_every_documented_tab_number() {
        assert_eq!(Tab::from_index(1), Tab::Overview);
        assert_eq!(Tab::from_index(2), Tab::Cpu);
        assert_eq!(Tab::from_index(3), Tab::Memory);
        assert_eq!(Tab::from_index(4), Tab::Disk);
        assert_eq!(Tab::from_index(5), Tab::Network);
        assert_eq!(Tab::from_index(6), Tab::Process);
    }

    #[test]
    fn q_sets_the_quit_flag() {
        let mut app = app_with(vec![]);
        assert!(!app.should_quit);
        press(&mut app, KeyCode::Char('q'));
        assert!(app.should_quit);
    }

    #[test]
    fn repeating_a_sort_key_toggles_direction_but_a_new_key_starts_descending() {
        let mut state = ProcessListState::default();
        // Default is CPU, descending.
        state.apply_sort(SortColumn::Cpu);
        assert!(state.sort_ascending, "same column should flip direction");
        state.apply_sort(SortColumn::Cpu);
        assert!(!state.sort_ascending, "and flip back");

        state.apply_sort(SortColumn::Cpu);
        state.apply_sort(SortColumn::Name);
        assert_eq!(state.sort_by, SortColumn::Name);
        assert!(
            !state.sort_ascending,
            "switching column should reset to descending"
        );
    }

    #[test]
    fn sorting_resets_the_scroll_position() {
        let mut state = ProcessListState {
            scroll_offset: 12,
            ..Default::default()
        };
        state.apply_sort(SortColumn::Memory);
        assert_eq!(state.scroll_offset, 0);
    }

    #[test]
    fn slash_enters_filter_mode_and_jumps_to_the_process_view() {
        let mut app = app_with(vec![]);
        press(&mut app, KeyCode::Char('/'));
        assert!(app.process_list.filter_mode);
        assert_eq!(app.active_tab, Tab::Process);
    }

    #[test]
    fn typing_in_filter_mode_builds_the_query_instead_of_switching_tabs() {
        let mut app = app_with(vec![]);
        press(&mut app, KeyCode::Char('/'));
        for c in "3ab".chars() {
            press(&mut app, KeyCode::Char(c));
        }
        assert_eq!(app.process_list.filter, "3ab");
        assert_eq!(
            app.active_tab,
            Tab::Process,
            "'3' must be text here, not a tab jump"
        );
    }

    #[test]
    fn backspace_removes_one_character_of_the_query() {
        let mut app = app_with(vec![]);
        press(&mut app, KeyCode::Char('/'));
        press(&mut app, KeyCode::Char('a'));
        press(&mut app, KeyCode::Char('b'));
        press(&mut app, KeyCode::Backspace);
        assert_eq!(app.process_list.filter, "a");
    }

    #[test]
    fn esc_in_filter_mode_clears_the_query_and_leaves_the_mode() {
        let mut app = app_with(vec![]);
        press(&mut app, KeyCode::Char('/'));
        press(&mut app, KeyCode::Char('a'));
        press(&mut app, KeyCode::Esc);
        assert!(!app.process_list.filter_mode);
        assert_eq!(app.process_list.filter, "");
    }

    #[test]
    fn enter_keeps_the_query_but_leaves_filter_mode() {
        let mut app = app_with(vec![]);
        press(&mut app, KeyCode::Char('/'));
        press(&mut app, KeyCode::Char('a'));
        press(&mut app, KeyCode::Enter);
        assert!(!app.process_list.filter_mode);
        assert_eq!(app.process_list.filter, "a");
    }

    #[test]
    fn scrolling_stops_at_the_end_of_the_list() {
        let mut app = app_with(vec![proc_named("a"), proc_named("b")]);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Down);
        assert_eq!(
            app.process_list.scroll_offset, 1,
            "2 rows means max offset 1"
        );
    }

    #[test]
    fn scrolling_stops_at_the_top() {
        let mut app = app_with(vec![proc_named("a"), proc_named("b")]);
        press(&mut app, KeyCode::Up);
        assert_eq!(app.process_list.scroll_offset, 0);
    }

    #[test]
    fn scroll_bounds_follow_the_filtered_list_not_the_full_one() {
        let mut app = app_with(vec![
            proc_named("safari"),
            proc_named("chrome"),
            proc_named("code"),
        ]);
        app.process_list.filter = "c".to_string(); // matches chrome and code, not safari
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Down);
        assert_eq!(
            app.process_list.scroll_offset, 1,
            "only 2 rows match, so offset must not reach 2"
        );
    }
}
