use crate::models::{CategoryRule, Transaction};
use anyhow::{Context, Result};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;

pub const UNCATEGORIZED: &str = "Uncategorized";

const DATE_HEADERS: &[&str] = &["date", "transaction date", "posted date"];
const PAYEE_HEADERS: &[&str] = &["payee", "description", "merchant", "name"];
const AMOUNT_HEADERS: &[&str] = &["amount", "debit", "transaction amount"];
const DATE_FORMATS: &[&str] = &["%Y-%m-%d", "%m/%d/%Y", "%m/%d/%y"];

fn find_column(headers: &csv::StringRecord, candidates: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|h| candidates.contains(&h.trim().to_lowercase().as_str()))
}

fn parse_date(s: &str) -> Result<NaiveDate> {
    DATE_FORMATS
        .iter()
        .find_map(|fmt| NaiveDate::parse_from_str(s.trim(), fmt).ok())
        .with_context(|| format!("unrecognized date format: '{s}'"))
}

/// Reads a bank CSV export, mapping varying header names (spec section 6.1)
/// onto Date/Payee/Amount. Every row starts tagged UNCATEGORIZED; callers
/// apply rules and prompt for the rest.
// ponytail: single Amount column only — banks with separate debit/credit
// columns aren't merged; add that mapping if a real export needs it.
pub fn parse_csv(path: &Path) -> Result<Vec<Transaction>> {
    let mut reader = csv::Reader::from_path(path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    let headers = reader.headers()?.clone();
    let date_idx = find_column(&headers, DATE_HEADERS).context("no recognizable date column")?;
    let payee_idx = find_column(&headers, PAYEE_HEADERS).context("no recognizable payee column")?;
    let amount_idx =
        find_column(&headers, AMOUNT_HEADERS).context("no recognizable amount column")?;

    let mut transactions = Vec::new();
    for record in reader.records() {
        let record = record?;
        let date = parse_date(record.get(date_idx).unwrap_or_default())?;
        let payee = record.get(payee_idx).unwrap_or_default().trim().to_string();
        let amount_str = record
            .get(amount_idx)
            .unwrap_or_default()
            .trim()
            .replace(['$', ','], "");
        let amount = Decimal::from_str(&amount_str)
            .with_context(|| format!("invalid amount '{amount_str}'"))?;
        transactions.push(Transaction::new(date, amount, payee, UNCATEGORIZED));
    }
    Ok(transactions)
}

/// Assigns a category to every transaction matching a rule (spec section 6.1 step 3).
pub fn apply_rules(transactions: &mut [Transaction], rules: &[CategoryRule]) {
    for tx in transactions.iter_mut() {
        if let Some(rule) = rules.iter().find(|r| r.matches(&tx.payee)) {
            tx.category = rule.target_category.clone();
        }
    }
}

/// Splits into (categorized, uncategorized) per spec section 6.1 step 4.
pub fn partition_by_category(transactions: Vec<Transaction>) -> (Vec<Transaction>, Vec<Transaction>) {
    transactions
        .into_iter()
        .partition(|t| t.category != UNCATEGORIZED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_varying_headers_and_tags_uncategorized() {
        let path = std::env::temp_dir().join(format!("clifi_csv_test_{}.csv", std::process::id()));
        std::fs::write(&path, "Transaction Date,Merchant,Amount\n2024-01-15,UBER TRIP,-12.50\n").unwrap();

        let transactions = parse_csv(&path).unwrap();
        std::fs::remove_file(&path).ok();

        assert_eq!(transactions.len(), 1);
        assert_eq!(transactions[0].payee, "UBER TRIP");
        assert_eq!(transactions[0].amount, Decimal::from_str("-12.50").unwrap());
        assert_eq!(transactions[0].category, UNCATEGORIZED);
    }

    #[test]
    fn apply_rules_and_partition() {
        let mut transactions = vec![
            Transaction::new(NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(), Decimal::from_str("-10").unwrap(), "UBER TRIP", UNCATEGORIZED),
            Transaction::new(NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(), Decimal::from_str("-20").unwrap(), "MYSTERY SHOP", UNCATEGORIZED),
        ];
        let rules = vec![CategoryRule {
            keyword: "UBER".into(),
            target_category: "Transportation".into(),
            is_exact_match: false,
        }];
        apply_rules(&mut transactions, &rules);
        let (categorized, uncategorized) = partition_by_category(transactions);

        assert_eq!(categorized.len(), 1);
        assert_eq!(categorized[0].category, "Transportation");
        assert_eq!(uncategorized.len(), 1);
        assert_eq!(uncategorized[0].payee, "MYSTERY SHOP");
    }
}
