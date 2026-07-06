use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryRule {
    /// The substring to search for in the payee description (e.g., "UBER")
    pub keyword: String,
    /// The category to automatically assign (e.g., "Transportation")
    pub target_category: String,
    /// Exact match or partial match flag
    pub is_exact_match: bool,
}

impl CategoryRule {
    /// Case-insensitive match of this rule against a payee string.
    pub fn matches(&self, payee: &str) -> bool {
        if self.is_exact_match {
            payee.eq_ignore_ascii_case(&self.keyword)
        } else {
            payee
                .to_ascii_uppercase()
                .contains(&self.keyword.to_ascii_uppercase())
        }
    }
}
