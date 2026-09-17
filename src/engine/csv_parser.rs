use crate::models::{CategoryRule, Transaction};
use anyhow::{bail, Context, Result};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;

pub const UNCATEGORIZED: &str = "Uncategorized";

const DATE_HEADERS: &[&str] = &["date", "transaction date", "posted date"];
const PAYEE_HEADERS: &[&str] = &["payee", "description", "merchant", "name", "narration"];
const AMOUNT_HEADERS: &[&str] = &["amount", "transaction amount"];
const DEBIT_HEADERS: &[&str] = &["debit", "withdrawal", "withdrawals", "withdrawal amt."];
const CREDIT_HEADERS: &[&str] = &["credit", "deposit", "deposits", "deposit amt."];
// Two-digit-year formats come first so "01/08/26" isn't read as year 0026.
// A file's format is the first one that parses every date in it, so day-first
// files (e.g. Indian banks) are detected once any day exceeds 12.
// ponytail: an all-days-<=12 day-first file is misread as month-first; add a --date-format flag if that bites.
const DATE_FORMATS: &[&str] = &["%Y-%m-%d", "%m/%d/%y", "%m/%d/%Y", "%d/%m/%y", "%d/%m/%Y"];

fn find_column(headers: &csv::StringRecord, candidates: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|h| candidates.contains(&h.trim().to_lowercase().as_str()))
}

fn date_cell(record: &csv::StringRecord, idx: usize) -> &str {
    record.get(idx).unwrap_or_default().trim()
}

/// Parses a currency cell, stripping `$`/`₹`/`,`; blank cells (common in
/// debit/credit columns for the row's non-applicable side) parse as zero.
fn parse_amount_cell(s: &str) -> Result<Decimal> {
    let cleaned = s.trim().replace(['$', '₹', ','], "");
    if cleaned.is_empty() {
        return Ok(Decimal::ZERO);
    }
    Decimal::from_str(&cleaned).with_context(|| format!("invalid amount '{s}'"))
}

enum AmountColumns {
    Single(usize),
    DebitCredit(Option<usize>, Option<usize>),
}

fn find_amount_columns(headers: &csv::StringRecord) -> Result<AmountColumns> {
    if let Some(idx) = find_column(headers, AMOUNT_HEADERS) {
        return Ok(AmountColumns::Single(idx));
    }
    let debit_idx = find_column(headers, DEBIT_HEADERS);
    let credit_idx = find_column(headers, CREDIT_HEADERS);
    if debit_idx.is_none() && credit_idx.is_none() {
        bail!("no recognizable amount, debit, or credit column");
    }
    Ok(AmountColumns::DebitCredit(debit_idx, credit_idx))
}

fn read_amount(record: &csv::StringRecord, columns: &AmountColumns) -> Result<Decimal> {
    match columns {
        AmountColumns::Single(idx) => parse_amount_cell(record.get(*idx).unwrap_or_default()),
        AmountColumns::DebitCredit(debit_idx, credit_idx) => {
            let debit = debit_idx
                .map(|i| parse_amount_cell(record.get(i).unwrap_or_default()))
                .transpose()?
                .unwrap_or(Decimal::ZERO);
            let credit = credit_idx
                .map(|i| parse_amount_cell(record.get(i).unwrap_or_default()))
                .transpose()?
                .unwrap_or(Decimal::ZERO);
            Ok(credit - debit)
        }
    }
}

/// Reads a bank CSV export, mapping varying header names (spec section 6.1)
/// onto Date/Payee/Amount. Falls back to separate Debit/Credit columns
/// (amount = credit - debit) when there's no single Amount column. Every row
/// starts tagged UNCATEGORIZED; callers apply rules and prompt for the rest.
pub fn parse_csv(path: &Path) -> Result<Vec<Transaction>> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_path(path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    let mut records = reader.records();

    // Bank statements often put an account-details preamble above the header row.
    let (date_idx, payee_idx, amount_columns) = loop {
        let headers = records
            .next()
            .context("no header row with recognizable date, payee, and amount columns")??;
        if let (Some(d), Some(p), Ok(a)) = (
            find_column(&headers, DATE_HEADERS),
            find_column(&headers, PAYEE_HEADERS),
            find_amount_columns(&headers),
        ) {
            break (d, p, a);
        }
    };

    // Rows without a date (separators, blank lines, summary footers) aren't transactions.
    let rows: Vec<csv::StringRecord> = records
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|r| {
            DATE_FORMATS
                .iter()
                .any(|fmt| NaiveDate::parse_from_str(date_cell(r, date_idx), fmt).is_ok())
        })
        .collect();
    let date_format = DATE_FORMATS
        .iter()
        .find(|fmt| {
            rows.iter()
                .all(|r| NaiveDate::parse_from_str(date_cell(r, date_idx), fmt).is_ok())
        })
        .context("dates in the file don't share one recognizable format")?;

    let mut transactions = Vec::new();
    for record in rows {
        let date = NaiveDate::parse_from_str(date_cell(&record, date_idx), date_format)?;
        let payee = record.get(payee_idx).unwrap_or_default().trim().to_string();
        let amount = read_amount(&record, &amount_columns)?;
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
    fn maps_separate_debit_and_credit_columns() {
        let path = std::env::temp_dir().join(format!("clifi_csv_test_dc_{}.csv", std::process::id()));
        std::fs::write(
            &path,
            "Date,Description,Debit,Credit\n2024-01-15,COFFEE SHOP,4.50,\n2024-01-16,PAYCHECK,,1200.00\n",
        )
        .unwrap();

        let transactions = parse_csv(&path).unwrap();
        std::fs::remove_file(&path).ok();

        assert_eq!(transactions.len(), 2);
        assert_eq!(transactions[0].amount, Decimal::from_str("-4.50").unwrap());
        assert_eq!(transactions[1].amount, Decimal::from_str("1200.00").unwrap());
    }

    #[test]
    fn skips_bank_preamble_and_footer_with_day_first_dates() {
        let path = std::env::temp_dir().join(format!("clifi_csv_test_hdfc_{}.csv", std::process::id()));
        std::fs::write(
            &path,
            "HDFC BANK Ltd.,,,,,,
,,,,Cust ID :123,,
             Date,Narration,Chq./Ref.No.,Value Dt,Withdrawal Amt.,Deposit Amt.,Closing Balance
             ********,*****,****,****,****,****,****
             01/08/26,UPI-ZOMATO,0001,01/08/26,187.65,,47737.87
             29/08/26,SALARY,0002,29/08/26,,5000,52737.87
             ,,,,,,
Opening Balance,,,,Debits,Credits,Closing Bal
48625.52,,,,187.65,5000,52737.87
             ---  End Of Statement ---,,,,,,
",
        )
        .unwrap();

        let transactions = parse_csv(&path).unwrap();
        std::fs::remove_file(&path).ok();

        assert_eq!(transactions.len(), 2);
        assert_eq!(transactions[0].date, NaiveDate::from_ymd_opt(2026, 8, 1).unwrap());
        assert_eq!(transactions[0].payee, "UPI-ZOMATO");
        assert_eq!(transactions[0].amount, Decimal::from_str("-187.65").unwrap());
        assert_eq!(transactions[1].amount, Decimal::from_str("5000").unwrap());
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
