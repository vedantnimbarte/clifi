use crate::models::Transaction;
use chrono::Datelike;
use rust_decimal::Decimal;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub struct RecurringCharge {
    pub payee: String,
    pub amount: Decimal,
    pub months_seen: usize,
}

/// Flags charges with the same payee and amount appearing in at least two
/// distinct months (PRD "Recurring Expense Detection") — a simple heuristic
/// to spot forgotten subscriptions, not a strict monthly-cadence check.
// ponytail: months don't need to be consecutive; a twice-a-year charge would
// also be flagged once it hits 2 distinct months. Tighten if false positives show up.
pub fn detect_recurring(transactions: &[Transaction]) -> Vec<RecurringCharge> {
    let mut months_by_charge: HashMap<(String, Decimal), HashSet<(i32, u32)>> = HashMap::new();

    for tx in transactions {
        // Only outgoing charges can be subscriptions; skip income deposits.
        if !tx.is_expense() {
            continue;
        }
        let key = (tx.payee.trim().to_uppercase(), tx.amount);
        months_by_charge
            .entry(key)
            .or_default()
            .insert((tx.date.year(), tx.date.month()));
    }

    let mut recurring: Vec<RecurringCharge> = months_by_charge
        .into_iter()
        .filter(|(_, months)| months.len() >= 2)
        .map(|((payee, amount), months)| RecurringCharge {
            payee,
            amount,
            months_seen: months.len(),
        })
        .collect();

    recurring.sort_by_key(|c| std::cmp::Reverse(c.months_seen));
    recurring
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use std::str::FromStr;

    fn tx(year: i32, month: u32, payee: &str, amount: &str) -> Transaction {
        Transaction::new(
            NaiveDate::from_ymd_opt(year, month, 1).unwrap(),
            Decimal::from_str(amount).unwrap(),
            payee,
            "Uncategorized",
        )
    }

    #[test]
    fn flags_charges_seen_in_multiple_months() {
        let transactions = vec![
            tx(2026, 5, "NETFLIX", "-15.49"),
            tx(2026, 6, "NETFLIX", "-15.49"),
            tx(2026, 7, "NETFLIX", "-15.49"),
            tx(2026, 7, "ONE OFF PURCHASE", "-42.00"),
        ];

        let recurring = detect_recurring(&transactions);

        assert_eq!(recurring.len(), 1);
        assert_eq!(recurring[0].payee, "NETFLIX");
        assert_eq!(recurring[0].months_seen, 3);
    }

    #[test]
    fn ignores_single_month_charges() {
        let transactions = vec![tx(2026, 7, "ONE OFF PURCHASE", "-42.00")];
        assert!(detect_recurring(&transactions).is_empty());
    }
}
