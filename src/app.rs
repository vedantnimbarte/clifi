use crate::models::{AppStore, Transaction};
use crate::ui;
use anyhow::Result;
use chrono::{Datelike, NaiveDate};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::execute;
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::widgets::TableState;
use ratatui::Terminal;
use std::io::stdout;
use std::time::Duration;

pub enum ActiveTab {
    Dashboard,
    Ledger,
    Settings,
}

/// Temporal filter for the ledger (PRD section 3.4). Cycled with `t`.
#[derive(Clone, Copy, PartialEq)]
pub enum DateFilter {
    All,
    Last30Days,
    CurrentMonth,
    CurrentYear,
}

impl DateFilter {
    pub fn label(self) -> &'static str {
        match self {
            DateFilter::All => "All time",
            DateFilter::Last30Days => "Last 30 days",
            DateFilter::CurrentMonth => "Current month",
            DateFilter::CurrentYear => "This year",
        }
    }

    fn next(self) -> Self {
        match self {
            DateFilter::All => DateFilter::Last30Days,
            DateFilter::Last30Days => DateFilter::CurrentMonth,
            DateFilter::CurrentMonth => DateFilter::CurrentYear,
            DateFilter::CurrentYear => DateFilter::All,
        }
    }

    fn includes(self, date: NaiveDate, today: NaiveDate) -> bool {
        match self {
            DateFilter::All => true,
            DateFilter::Last30Days => date <= today && (today - date).num_days() < 30,
            DateFilter::CurrentMonth => date.year() == today.year() && date.month() == today.month(),
            DateFilter::CurrentYear => date.year() == today.year(),
        }
    }
}

pub struct AppState {
    pub active_tab: ActiveTab,
    pub search_query: String,
    pub is_searching: bool,
    pub date_filter: DateFilter,
    pub store: AppStore,
    pub table_state: TableState,
    should_quit: bool,
}

impl AppState {
    pub fn new(store: AppStore) -> Self {
        Self {
            active_tab: ActiveTab::Dashboard,
            search_query: String::new(),
            is_searching: false,
            date_filter: DateFilter::All,
            store,
            table_state: TableState::default(),
            should_quit: false,
        }
    }

    pub fn filtered_transactions(&self) -> Vec<&Transaction> {
        let today = chrono::Local::now().date_naive();
        let query = self.search_query.to_lowercase();
        self.store
            .transactions
            .iter()
            .filter(|t| self.date_filter.includes(t.date, today))
            .filter(|t| {
                query.is_empty()
                    || t.payee.to_lowercase().contains(&query)
                    || t.category.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn next_row(&mut self) {
        let len = self.filtered_transactions().len();
        if len == 0 {
            return;
        }
        let next = self.table_state.selected().map_or(0, |i| (i + 1).min(len - 1));
        self.table_state.select(Some(next));
    }

    fn prev_row(&mut self) {
        let next = self.table_state.selected().map_or(0, |i| i.saturating_sub(1));
        self.table_state.select(Some(next));
    }

    fn next_tab(&mut self) {
        self.active_tab = match self.active_tab {
            ActiveTab::Dashboard => ActiveTab::Ledger,
            ActiveTab::Ledger => ActiveTab::Settings,
            ActiveTab::Settings => ActiveTab::Dashboard,
        };
    }

    fn prev_tab(&mut self) {
        self.active_tab = match self.active_tab {
            ActiveTab::Dashboard => ActiveTab::Settings,
            ActiveTab::Ledger => ActiveTab::Dashboard,
            ActiveTab::Settings => ActiveTab::Ledger,
        };
    }

    fn handle_key(&mut self, key: KeyCode) {
        if self.is_searching {
            match key {
                KeyCode::Enter | KeyCode::Esc => self.is_searching = false,
                KeyCode::Backspace => {
                    self.search_query.pop();
                }
                KeyCode::Char(c) => self.search_query.push(c),
                _ => {}
            }
            return;
        }
        match key {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('h') | KeyCode::Left => self.prev_tab(),
            KeyCode::Char('l') | KeyCode::Right => self.next_tab(),
            KeyCode::Char('j') | KeyCode::Down => self.next_row(),
            KeyCode::Char('k') | KeyCode::Up => self.prev_row(),
            KeyCode::Char('/') => {
                self.is_searching = true;
                self.search_query.clear();
            }
            KeyCode::Char('t') => {
                self.date_filter = self.date_filter.next();
                self.table_state.select(Some(0));
            }
            _ => {}
        }
    }
}

pub fn run(store: AppStore) -> Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(out))?;

    let mut state = AppState::new(store);
    let result = event_loop(&mut terminal, &mut state);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn event_loop<B: Backend>(terminal: &mut Terminal<B>, state: &mut AppState) -> Result<()> {
    loop {
        terminal.draw(|frame| ui::draw(frame, state))?;
        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    state.handle_key(key.code);
                }
            }
        }
        if state.should_quit {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_filter_includes() {
        let today = NaiveDate::from_ymd_opt(2026, 7, 6).unwrap();
        let this_month = NaiveDate::from_ymd_opt(2026, 7, 1).unwrap();
        let last_month = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        let last_year = NaiveDate::from_ymd_opt(2025, 12, 1).unwrap();

        assert!(DateFilter::All.includes(last_year, today));

        assert!(DateFilter::Last30Days.includes(this_month, today));
        assert!(!DateFilter::Last30Days.includes(last_month, today));

        assert!(DateFilter::CurrentMonth.includes(this_month, today));
        assert!(!DateFilter::CurrentMonth.includes(last_month, today));

        assert!(DateFilter::CurrentYear.includes(last_month, today));
        assert!(!DateFilter::CurrentYear.includes(last_year, today));
    }
}
