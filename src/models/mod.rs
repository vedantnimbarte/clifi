pub mod rules;
pub mod transaction;

pub use rules::CategoryRule;
pub use transaction::{Transaction, BASE_CURRENCY};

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
}
