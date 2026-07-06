pub mod dashboard;
pub mod ledger;
pub mod theme;

use crate::app::{ActiveTab, AppState};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Tabs};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, state: &mut AppState) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(frame.area());

    let titles = ["Dashboard", "Ledger", "Settings"].map(Line::from);
    let selected = match state.active_tab {
        ActiveTab::Dashboard => 0,
        ActiveTab::Ledger => 1,
        ActiveTab::Settings => 2,
    };
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title("CLI-Fi"))
        .select(selected)
        .highlight_style(Style::default().fg(theme::ACCENT));
    frame.render_widget(tabs, chunks[0]);

    match state.active_tab {
        ActiveTab::Dashboard => dashboard::draw(frame, state, chunks[1]),
        ActiveTab::Ledger => ledger::draw(frame, state, chunks[1]),
        ActiveTab::Settings => draw_settings(frame, state, chunks[1]),
    }

    let footer = if state.is_searching {
        format!("search: {}_", state.search_query)
    } else {
        format!(
            "j/k move · h/l tabs · / search · t date filter [{}] · q quit",
            state.date_filter.label()
        )
    };
    frame.render_widget(Paragraph::new(footer), chunks[2]);
}

fn draw_settings(frame: &mut Frame, state: &AppState, area: Rect) {
    let text = format!(
        "{} categories, {} rules configured",
        state.store.categories.len(),
        state.store.rules.len()
    );
    frame.render_widget(
        Paragraph::new(text).block(Block::default().borders(Borders::ALL).title("Settings")),
        area,
    );
}
