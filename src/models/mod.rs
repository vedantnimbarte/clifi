pub mod rules;
pub mod transaction;

pub use rules::CategoryRule;
pub use transaction::Transaction;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AppStore {
    pub transactions: Vec<Transaction>,
    pub rules: Vec<CategoryRule>,
    pub categories: Vec<String>,
}
