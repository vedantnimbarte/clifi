use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const BASE_CURRENCY: &str = "INR";

/// Formats a BASE_CURRENCY amount as rupees with Indian digit grouping,
/// e.g. -101863.97 -> "-₹1,01,863.97".
pub fn format_money(amount: Decimal) -> String {
    let rounded = amount.round_dp(2);
    let digits = format!("{:.2}", rounded.abs());
    let (int, frac) = digits.split_once('.').unwrap_or((&digits, "00"));
    let grouped = match int.len() {
        0..=3 => int.to_string(),
        len => {
            let (head, tail) = int.split_at(len - 3);
            let mut out = String::new();
            for (i, c) in head.chars().enumerate() {
                if i > 0 && (head.len() - i) % 2 == 0 {
                    out.push(',');
                }
                out.push(c);
            }
            format!("{out},{tail}")
        }
    };
    let sign = if rounded < Decimal::ZERO { "-" } else { "" };
    format!("{sign}₹{grouped}.{frac}")
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn formats_rupees_with_indian_grouping() {
        let f = |s: &str| format_money(Decimal::from_str(s).unwrap());
        assert_eq!(f("0"), "₹0.00");
        assert_eq!(f("187.65"), "₹187.65");
        assert_eq!(f("47925.5"), "₹47,925.50");
        assert_eq!(f("-101863.97"), "-₹1,01,863.97");
        assert_eq!(f("12345678.123"), "₹1,23,45,678.12");
    }
}
