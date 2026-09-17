use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use rust_decimal::Decimal;

#[derive(Parser)]
#[command(name = "clifi", version, about = "Terminal-native expense tracking")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Launch the interactive terminal dashboard
    Ui,
    /// Add a new expense (interactive if no flags provided)
    Add {
        #[arg(short, long)]
        amount: Option<Decimal>,
        #[arg(short, long)]
        category: Option<String>,
        #[arg(short, long)]
        desc: Option<String>,
        /// Currency code (defaults to USD)
        #[arg(long)]
        currency: Option<String>,
        /// Date as YYYY-MM-DD (defaults to today)
        #[arg(long)]
        date: Option<NaiveDate>,
    },
    /// List all transactions
    List,
    /// Ingest a bank statement CSV
    Import {
        /// Path to the CSV file
        path: String,
        /// Put every transaction in this category, skipping rules and prompts
        #[arg(short, long)]
        category: Option<String>,
    },
    /// Export the database to a standard format
    Export {
        #[arg(short, long, default_value = "csv")]
        format: String,
        /// Only export transactions in this category
        #[arg(long)]
        category: Option<String>,
    },
    /// Set or view a monthly spending limit for a category
    Budget {
        category: String,
        /// Monthly limit; omit to clear the budget for this category
        limit: Option<Decimal>,
    },
    /// Set the exchange rate for a currency (units of USD per 1 unit of it)
    Rate { currency: String, rate: Decimal },
    /// Manage auto-categorization rules
    Rules {
        #[command(subcommand)]
        action: RulesAction,
    },
    /// List charges that recur across multiple months (possible subscriptions)
    Recurring,
}

#[derive(Subcommand)]
pub enum RulesAction {
    /// List all saved rules
    List,
    /// Add a new rule
    Add {
        keyword: String,
        category: String,
        /// Require an exact payee match instead of substring
        #[arg(long)]
        exact: bool,
    },
    /// Remove a rule by its keyword
    Remove { keyword: String },
}
