use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const BASE_CURRENCY: &str = "USD";

fn default_currency() -> String {
    BASE_CURRENCY.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub date: NaiveDate,
    pub amount: Decimal, // ponytail: Decimal not f64 — exact money math
    pub payee: String,
    pub category: String,
    pub notes: Option<String>,
    #[serde(default = "default_currency")]
    pub currency: String,
}

impl Transaction {
    pub fn new(
        date: NaiveDate,
        amount: Decimal,
        payee: impl Into<String>,
        category: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            date,
            amount,
            payee: payee.into(),
            category: category.into(),
            notes: None,
            currency: default_currency(),
        }
    }

    /// Money-out convention: negative amount = money spent, positive = income.
    /// CSV import already signs this way (credit − debit); `add` negates to
    /// match. Used so income isn't tallied as spending.
    pub fn is_expense(&self) -> bool {
        self.amount < Decimal::ZERO
    }
}
