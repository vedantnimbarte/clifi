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

    let footer = if let Some(message) = &state.status_message {
        message.clone()
    } else if state.is_searching {
        format!("search: {}_", state.search_query)
    } else {
        format!(
            "j/k move · h/l tabs · / search · t date filter [{}] · [/] year · e export · d delete · q quit",
            state.date_filter.label()
        )
    };
    frame.render_widget(Paragraph::new(footer), chunks[2]);
}

fn draw_settings(frame: &mut Frame, state: &AppState, area: Rect) {
    let store = &state.store;
    let mut lines = vec![
        Line::from(format!(
            "{} categories, {} rules configured",
            store.categories.len(),
            store.rules.len()
        )),
        Line::from(""),
    ];

    lines.push(Line::from("Budgets:"));
    if store.budgets.is_empty() {
        lines.push(Line::from("  none set (clifi budget <category> <limit>)"));
    } else {
        for (category, limit) in &store.budgets {
            lines.push(Line::from(format!("  {category}: {}", crate::models::format_money(*limit))));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from("Exchange rates:"));
    if store.exchange_rates.is_empty() {
        lines.push(Line::from("  none set (clifi rate <currency> <rate>)"));
    } else {
        for (currency, rate) in &store.exchange_rates {
            lines.push(Line::from(format!("  1 {currency} = {rate} {}", crate::models::BASE_CURRENCY)));
        }
    }

    let recurring = crate::engine::recurring::detect_recurring(&store.transactions);
    lines.push(Line::from(""));
    lines.push(Line::from("Possible subscriptions:"));
    if recurring.is_empty() {
        lines.push(Line::from("  none detected"));
    } else {
        for charge in recurring.iter().take(5) {
            lines.push(Line::from(format!(
                "  {} - {} ({} months)",
                charge.payee, charge.amount, charge.months_seen
            )));
        }
    }

    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title("Settings")),
        area,
    );
}
