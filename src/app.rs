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

#[derive(PartialEq, Clone, Copy)]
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
}

#[derive(PartialEq, Clone, Copy)]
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
        let filter_lower = self.process_list.filter.to_ascii_lowercase();
        let filtered_count = metrics
            .processes
            .iter()
            .filter(|p| {
                filter_lower.is_empty() || p.name.to_ascii_lowercase().contains(&filter_lower)
            })
            .count();
        if self.process_list.scroll_offset + 1 < filtered_count {
            self.process_list.scroll_offset += 1;
            self.process_list
                .table_state
                .select(Some(self.process_list.scroll_offset));
        }
    }

    fn sort_processes(&mut self, col: SortColumn) {
        if self.process_list.sort_by == col {
            self.process_list.sort_ascending = !self.process_list.sort_ascending;
        } else {
            self.process_list.sort_by = col;
            self.process_list.sort_ascending = false;
        }
        self.process_list.scroll_offset = 0;
        self.process_list.table_state.select(Some(0));
    }

    fn enter_filter_mode(&mut self) {
        self.process_list.filter_mode = true;
        self.active_tab = Tab::Process;
    }

    fn exit_filter_mode(&mut self) {
        self.process_list.filter_mode = false;
    }
}
