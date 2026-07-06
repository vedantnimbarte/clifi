// ponytail: models/storage/engine aren't wired together until later phases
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        // No subcommand defaults to launching the dashboard (PRD flow 5.1).
        Some(Commands::Ui) | None => println!("[placeholder] launch TUI dashboard"),
        Some(Commands::Add { amount, category, desc }) => {
            println!(
                "[placeholder] add expense: amount={amount:?} category={category:?} desc={desc:?}"
            );
        }
        Some(Commands::Import { path }) => println!("[placeholder] import CSV from {path}"),
        Some(Commands::Export { format }) => println!("[placeholder] export as {format}"),
    }
    Ok(())
}
