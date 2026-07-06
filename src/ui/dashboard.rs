use crate::app::AppState;
use chrono::Datelike;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::{Bar, BarChart, BarGroup, Block, Borders, Paragraph};
use ratatui::Frame;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use std::collections::HashMap;

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).split(area);

    let today = chrono::Local::now().date_naive();
    let total_this_month: Decimal = state
        .store
        .transactions
        .iter()
        .filter(|t| t.date.year() == today.year() && t.date.month() == today.month())
        .map(|t| t.amount)
        .sum();

    frame.render_widget(
        Paragraph::new(format!("This month: {total_this_month}"))
            .block(Block::default().borders(Borders::ALL).title("Summary")),
        chunks[0],
    );

    let mut by_category: HashMap<&str, Decimal> = HashMap::new();
    for tx in &state.store.transactions {
        *by_category.entry(tx.category.as_str()).or_default() += tx.amount;
    }
    let mut totals: Vec<(&str, Decimal)> = by_category.into_iter().collect();
    totals.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()));
    totals.truncate(8);

    let bars: Vec<Bar> = totals
        .iter()
        .map(|(category, total)| {
            Bar::default()
                .label((*category).into())
                .value(total.abs().round().to_u64().unwrap_or(0))
        })
        .collect();

    let chart = BarChart::default()
        .block(Block::default().borders(Borders::ALL).title("Top Categories"))
        .data(BarGroup::default().bars(&bars))
        .bar_width(9);
    frame.render_widget(chart, chunks[1]);
}
