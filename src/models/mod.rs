pub mod rules;
pub mod transaction;

pub use rules::CategoryRule;
pub use transaction::{format_money, Transaction, BASE_CURRENCY};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AppStore {
    pub transactions: Vec<Transaction>,
    pub rules: Vec<CategoryRule>,
    pub categories: Vec<String>,
    /// Monthly spending limit per category (PRD "Budget Thresholds").
    #[serde(default)]
    pub budgets: HashMap<String, Decimal>,
    /// Currency code -> units of BASE_CURRENCY per 1 unit of that currency
    /// (PRD "Multi-Currency Support"). BASE_CURRENCY itself is implicitly 1.
    #[serde(default)]
    pub exchange_rates: HashMap<String, Decimal>,
}

impl AppStore {
    /// Converts an amount from `currency` into BASE_CURRENCY using the
    /// stored exchange rate, defaulting to 1 (no conversion) if unset.
    pub fn to_base_currency(&self, amount: Decimal, currency: &str) -> Decimal {
        if currency == BASE_CURRENCY {
            return amount;
        }
        amount * self.exchange_rates.get(currency).copied().unwrap_or(Decimal::ONE)
    }

    /// Amount a transaction contributes to spending, in BASE_CURRENCY. Income
    /// (positive amounts) contributes zero — only money-out counts as spend.
    pub fn spend_base(&self, tx: &Transaction) -> Decimal {
        if tx.is_expense() {
            self.to_base_currency(tx.amount, &tx.currency).abs()
        } else {
            Decimal::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use std::str::FromStr;

    fn tx(amount: &str, currency: &str) -> Transaction {
        let mut t = Transaction::new(
            NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
            Decimal::from_str(amount).unwrap(),
            "X",
            "Cat",
        );
        t.currency = currency.into();
        t
    }

    #[test]
    fn converts_foreign_currency_to_base() {
        let mut store = AppStore::default();
        store.exchange_rates.insert("EUR".into(), Decimal::from_str("1.1").unwrap());
        assert_eq!(
            store.to_base_currency(Decimal::from_str("10").unwrap(), "EUR"),
            Decimal::from_str("11.0").unwrap()
        );
        // Unknown/base currency passes through unchanged.
        assert_eq!(
            store.to_base_currency(Decimal::from_str("10").unwrap(), "INR"),
            Decimal::from_str("10").unwrap()
        );
    }

    #[test]
    fn income_does_not_count_as_spend() {
        let mut store = AppStore::default();
        store.exchange_rates.insert("EUR".into(), Decimal::from_str("1.1").unwrap());
        // Expense (negative) converts to positive spend in base currency.
        assert_eq!(store.spend_base(&tx("-10", "EUR")), Decimal::from_str("11.0").unwrap());
        // Income (positive) contributes zero spend.
        assert_eq!(store.spend_base(&tx("500", "INR")), Decimal::ZERO);
    }
}
