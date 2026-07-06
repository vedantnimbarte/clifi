use crate::models::{AppStore, Transaction};
use crate::ui;
use anyhow::Result;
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

pub struct AppState {
    pub active_tab: ActiveTab,
    pub search_query: String,
    pub is_searching: bool,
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
            store,
            table_state: TableState::default(),
            should_quit: false,
        }
    }

    pub fn filtered_transactions(&self) -> Vec<&Transaction> {
        if self.search_query.is_empty() {
            return self.store.transactions.iter().collect();
        }
        let query = self.search_query.to_lowercase();
        self.store
            .transactions
            .iter()
            .filter(|t| {
                t.payee.to_lowercase().contains(&query) || t.category.to_lowercase().contains(&query)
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
