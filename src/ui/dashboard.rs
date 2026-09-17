use crate::app::AppState;
use crate::models::{format_money, Transaction};
use crate::ui::theme;
use chrono::{Datelike, Duration, NaiveDate};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Bar, BarChart, BarGroup, Block, Borders, Paragraph, Sparkline};
use ratatui::Frame;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use std::collections::HashMap;

const TREND_DAYS: i64 = 14;

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let chunks = Layout::vertical([
        Constraint::Length(5),
        Constraint::Length(5),
        Constraint::Min(0),
    ])
    .split(area);

    draw_summary(frame, state, chunks[0]);
    draw_trend(frame, state, chunks[1]);
    draw_top_categories(frame, state, chunks[2]);
}

/// This month's spend, all-time incoming/outgoing/net, plus remaining budget (PRD "Summary Metrics"
/// and "Budget Thresholds"), converted to BASE_CURRENCY across currencies.
fn draw_summary(frame: &mut Frame, state: &AppState, area: Rect) {
    let today = chrono::Local::now().date_naive();
    let store = &state.store;

    let this_month = |t: &&Transaction| t.date.year() == today.year() && t.date.month() == today.month();

    let this_month_spend: Decimal = store
        .transactions
        .iter()
        .filter(this_month)
        .map(|t| store.spend_base(t))
        .sum();

    let (incoming, outgoing) = store.transactions.iter().fold(
        (Decimal::ZERO, Decimal::ZERO),
        |(incoming, outgoing), t| {
            let amount = store.to_base_currency(t.amount, &t.currency);
            if amount > Decimal::ZERO {
                (incoming + amount, outgoing)
            } else {
                (incoming, outgoing - amount)
            }
        },
    );

    let mut lines = vec![
        Line::from(format!("This month: {}", format_money(this_month_spend))),
        Line::from(format!(
            "All time: incoming {} | outgoing {} | net {}",
            format_money(incoming),
            format_money(outgoing),
            format_money(incoming - outgoing)
        )),
    ];

    let total_budget: Decimal = store.budgets.values().copied().sum();
    if total_budget > Decimal::ZERO {
        // Only spend in budgeted categories counts against the budget, so
        // unbudgeted spending doesn't distort "remaining".
        let budgeted_spend: Decimal = store
            .transactions
            .iter()
            .filter(this_month)
            .filter(|t| store.budgets.contains_key(&t.category))
            .map(|t| store.spend_base(t))
            .sum();
        let remaining = total_budget - budgeted_spend;
        let (label, style) = if remaining < Decimal::ZERO {
            (
                format!("Over budget by {}", format_money(remaining.abs())),
                Style::default().fg(theme::NEGATIVE),
            )
        } else {
            (format!("Budget remaining: {}", format_money(remaining)), Style::default())
        };
        lines.push(Line::from(Span::styled(label, style)));
    }

    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title("Summary")),
        area,
    );
}

/// Daily spending sparkline for the last TREND_DAYS days (PRD "Charts").
fn draw_trend(frame: &mut Frame, state: &AppState, area: Rect) {
    let today = chrono::Local::now().date_naive();
    let store = &state.store;

    let mut daily: HashMap<NaiveDate, Decimal> = HashMap::new();
    for tx in &store.transactions {
        let age = (today - tx.date).num_days();
        if (0..TREND_DAYS).contains(&age) {
            *daily.entry(tx.date).or_default() += store.spend_base(tx);
        }
    }

    let data: Vec<u64> = (0..TREND_DAYS)
        .rev()
        .map(|offset| {
            let day = today - Duration::days(offset);
            daily
                .get(&day)
                .copied()
                .unwrap_or(Decimal::ZERO)
                .round()
                .to_u64()
                .unwrap_or(0)
        })
        .collect();

    let sparkline = Sparkline::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Last {TREND_DAYS} days")),
        )
        .data(data)
        .style(Style::default().fg(theme::ACCENT));
    frame.render_widget(sparkline, area);
}

/// Top categories by spend, converted to BASE_CURRENCY; bars for categories
/// over their budget render in red (PRD "Budget Thresholds").
fn draw_top_categories(frame: &mut Frame, state: &AppState, area: Rect) {
    let store = &state.store;
    let mut by_category: HashMap<&str, Decimal> = HashMap::new();
    for tx in &store.transactions {
        let spend = store.spend_base(tx);
        if spend > Decimal::ZERO {
            *by_category.entry(tx.category.as_str()).or_default() += spend;
        }
    }
    let mut totals: Vec<(&str, Decimal)> = by_category.into_iter().collect();
    totals.sort_by_key(|(_, total)| std::cmp::Reverse(*total));
    totals.truncate(8);

    let bars: Vec<Bar> = totals
        .iter()
        .map(|(category, total)| {
            let over_budget = store
                .budgets
                .get(*category)
                .is_some_and(|limit| *total > *limit);
            let style = if over_budget {
                Style::default().fg(theme::NEGATIVE)
            } else {
                Style::default()
            };
            Bar::default()
                .label((*category).into())
                .value(total.round().to_u64().unwrap_or(0))
                .style(style)
        })
        .collect();

    let chart = BarChart::default()
        .block(Block::default().borders(Borders::ALL).title("Top Categories"))
        .data(BarGroup::default().bars(&bars))
        .bar_width(9);
    frame.render_widget(chart, area);
}
