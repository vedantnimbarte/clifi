// ponytail: ui/engine aren't wired together until later phases
#![allow(dead_code)]

mod app;
mod cli;
mod engine;
mod models;
mod storage;
mod ui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use models::Transaction;

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        // No subcommand defaults to launching the dashboard (PRD flow 5.1).
        Some(Commands::Ui) | None => println!("[placeholder] launch TUI dashboard"),
        Some(Commands::Add { amount, category, desc }) => add(amount, category, desc)?,
        Some(Commands::Import { path }) => println!("[placeholder] import CSV from {path}"),
        Some(Commands::Export { format }) => println!("[placeholder] export as {format}"),
    }
    Ok(())
}

fn add(
    amount: Option<rust_decimal::Decimal>,
    category: Option<String>,
    desc: Option<String>,
) -> Result<()> {
    // ponytail: interactive `inquire` wizard for missing flags is a later phase
    let (Some(amount), Some(category), Some(desc)) = (amount, category, desc) else {
        println!("interactive add wizard not yet implemented — pass --amount, --category, and --desc");
        return Ok(());
    };

    let mut store = storage::load()?;
    let tx = Transaction::new(chrono::Local::now().date_naive(), amount, desc, category);
    println!("Added {} ({}) [{}]", tx.amount, tx.payee, tx.category);
    store.transactions.push(tx);
    storage::save(&store)
}
