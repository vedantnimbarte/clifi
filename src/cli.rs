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
    },
    /// Ingest a bank statement CSV
    Import {
        /// Path to the CSV file
        path: String,
    },
    /// Export the database to a standard format
    Export {
        #[arg(short, long, default_value = "csv")]
        format: String,
    },
}
