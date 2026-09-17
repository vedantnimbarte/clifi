use crate::app::AppState;
use crate::models::{format_money, BASE_CURRENCY};
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Cell, Row, Table};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, state: &mut AppState, area: Rect) {
    let rows: Vec<Row> = state
        .filtered_transactions()
        .iter()
        .map(|t| {
            let amount = if t.currency == BASE_CURRENCY {
                format_money(t.amount)
            } else {
                format!("{} {}", t.amount, t.currency)
            };
            Row::new(vec![
                Cell::from(t.date.to_string()),
                Cell::from(t.payee.clone()),
                Cell::from(t.category.clone()),
                Cell::from(amount),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(12),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
        Constraint::Length(16),
    ];

    let table = Table::new(rows, widths)
        .header(
            Row::new(vec!["Date", "Payee", "Category", "Amount"])
                .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(Block::default().borders(Borders::ALL).title("Ledger"))
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    frame.render_stateful_widget(table, area, &mut state.table_state);
}
