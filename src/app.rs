use crate::models::{AppStore, Transaction};
use crate::ui;
use anyhow::Result;
use chrono::{Datelike, NaiveDate};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::execute;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::widgets::TableState;
use ratatui::Terminal;
use std::io::stdout;
use std::time::Duration;
use uuid::Uuid;

pub enum ActiveTab {
    Dashboard,
    Ledger,
    Settings,
}

/// Temporal filter for the ledger (PRD section 3.4). Cycled with `t`; when
/// on `Year`, `[`/`]` step to the previous/next year (for past tax years).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DateFilter {
    All,
    Last30Days,
    CurrentMonth,
    Year(i32),
}

impl DateFilter {
    pub fn label(self) -> String {
        match self {
            DateFilter::All => "All time".to_string(),
            DateFilter::Last30Days => "Last 30 days".to_string(),
            DateFilter::CurrentMonth => "Current month".to_string(),
            DateFilter::Year(y) => format!("Tax year {y}"),
        }
    }

    fn next(self, today: NaiveDate) -> Self {
        match self {
            DateFilter::All => DateFilter::Last30Days,
            DateFilter::Last30Days => DateFilter::CurrentMonth,
            DateFilter::CurrentMonth => DateFilter::Year(today.year()),
            DateFilter::Year(_) => DateFilter::All,
        }
    }

    fn shift_year(&mut self, delta: i32) {
        if let DateFilter::Year(y) = self {
            *y += delta;
        }
    }

    fn includes(self, date: NaiveDate, today: NaiveDate) -> bool {
        match self {
            DateFilter::All => true,
            DateFilter::Last30Days => date <= today && (today - date).num_days() < 30,
            DateFilter::CurrentMonth => date.year() == today.year() && date.month() == today.month(),
            DateFilter::Year(y) => date.year() == y,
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
    pub status_message: Option<String>,
    /// Set while awaiting `y` to confirm deleting this transaction.
    pending_delete: Option<Uuid>,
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
            status_message: None,
            pending_delete: None,
            should_quit: false,
        }
    }

    /// Filters by date range and a fuzzy match on payee/category (PRD
    /// "Fuzzy Search").
    pub fn filtered_transactions(&self) -> Vec<&Transaction> {
        let today = chrono::Local::now().date_naive();
        let matcher = SkimMatcherV2::default();
        self.store
            .transactions
            .iter()
            .filter(|t| self.date_filter.includes(t.date, today))
            .filter(|t| {
                self.search_query.is_empty()
                    || matcher.fuzzy_match(&t.payee, &self.search_query).is_some()
                    || matcher.fuzzy_match(&t.category, &self.search_query).is_some()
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

    /// Exports the ledger's current date/search filter view (PRD "Export
    /// filtered views") to a CSV, reusing the CLI's writer.
    fn export_filtered(&mut self) {
        let transactions = self.filtered_transactions();
        let count = transactions.len();
        const PATH: &str = "clifi_export_filtered.csv";
        self.status_message = Some(match crate::write_transactions_csv(&transactions, PATH) {
            Ok(()) => format!("Exported {count} transactions to {PATH}"),
            Err(e) => format!("Export failed: {e}"),
        });
    }

    /// Stages the selected ledger row for deletion, awaiting `y` to confirm
    /// (guards against accidental data loss).
    fn request_delete(&mut self) {
        let selected = self
            .table_state
            .selected()
            .and_then(|i| self.filtered_transactions().get(i).map(|t| (t.id, t.payee.clone())));
        if let Some((id, payee)) = selected {
            self.pending_delete = Some(id);
            self.status_message = Some(format!("Delete \"{payee}\"? Press y to confirm"));
        }
    }

    /// Removes the staged transaction and persists the store to disk.
    fn confirm_delete(&mut self, id: Uuid) {
        self.pending_delete = None;
        self.store.transactions.retain(|t| t.id != id);
        self.table_state.select(Some(0));
        self.status_message = Some(match crate::storage::save(&self.store) {
            Ok(()) => "Deleted transaction".to_string(),
            Err(e) => format!("Delete failed to save: {e}"),
        });
    }

    fn handle_key(&mut self, key: KeyCode) {
        if let Some(id) = self.pending_delete {
            if let KeyCode::Char('y') = key {
                self.confirm_delete(id);
            } else {
                self.pending_delete = None;
                self.status_message = Some("Delete cancelled".to_string());
            }
            return;
        }
        self.status_message = None;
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
                self.date_filter = self.date_filter.next(chrono::Local::now().date_naive());
                self.table_state.select(Some(0));
            }
            KeyCode::Char('[') => {
                self.date_filter.shift_year(-1);
                self.table_state.select(Some(0));
            }
            KeyCode::Char(']') => {
                self.date_filter.shift_year(1);
                self.table_state.select(Some(0));
            }
            KeyCode::Char('e') => self.export_filtered(),
            KeyCode::Char('d') if matches!(self.active_tab, ActiveTab::Ledger) => {
                self.request_delete()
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
        if event::poll(Duration::from_millis(200))?
            && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press {
                    state.handle_key(key.code);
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

        assert!(DateFilter::Year(2026).includes(last_month, today));
        assert!(!DateFilter::Year(2026).includes(last_year, today));
        assert!(DateFilter::Year(2025).includes(last_year, today));
    }

    #[test]
    fn date_filter_cycles_through_year_and_back_to_all() {
        let today = NaiveDate::from_ymd_opt(2026, 7, 6).unwrap();
        let mut filter = DateFilter::All;
        filter = filter.next(today);
        assert!(matches!(filter, DateFilter::Last30Days));
        filter = filter.next(today);
        assert!(matches!(filter, DateFilter::CurrentMonth));
        filter = filter.next(today);
        assert_eq!(filter, DateFilter::Year(2026));
        filter = filter.next(today);
        assert_eq!(filter, DateFilter::All);
    }

    #[test]
    fn shift_year_only_affects_year_variant() {
        let mut filter = DateFilter::Year(2026);
        filter.shift_year(-1);
        assert_eq!(filter, DateFilter::Year(2025));

        let mut filter = DateFilter::CurrentMonth;
        filter.shift_year(-1);
        assert_eq!(filter, DateFilter::CurrentMonth);
    }
}
