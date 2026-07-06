mod app;
mod cli;
mod engine;
mod models;
mod storage;
mod ui;

use anyhow::{bail, Result};
use clap::Parser;
use cli::{Cli, Commands};
use models::{AppStore, CategoryRule, Transaction};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        // No subcommand defaults to launching the dashboard (PRD flow 5.1).
        Some(Commands::Ui) | None => println!("[placeholder] launch TUI dashboard"),
        Some(Commands::Add { amount, category, desc }) => add(amount, category, desc)?,
        Some(Commands::Import { path }) => import(&path)?,
        Some(Commands::Export { format }) => export(&format)?,
    }
    Ok(())
}

fn add(amount: Option<Decimal>, category: Option<String>, desc: Option<String>) -> Result<()> {
    let mut store = storage::load()?;

    let amount = match amount {
        Some(a) => a,
        None => Decimal::from_str(inquire::Text::new("Amount:").prompt()?.trim())?,
    };
    let desc = match desc {
        Some(d) => d,
        None => inquire::Text::new("Description:").prompt()?,
    };
    let category = match category {
        Some(c) => c,
        None => prompt_category(&store.categories, &desc)?,
    };
    if !store.categories.contains(&category) {
        store.categories.push(category.clone());
    }

    let tx = Transaction::new(chrono::Local::now().date_naive(), amount, desc, category);
    println!("Added {} ({}) [{}]", tx.amount, tx.payee, tx.category);
    store.transactions.push(tx);
    storage::save(&store)
}

/// Prompts the user to pick an existing category or type a new one
/// (spec section 6.1 step 5 / PRD "Fallback Prompting").
fn prompt_category(existing: &[String], payee: &str) -> Result<String> {
    const NEW_CATEGORY: &str = "<new category>";
    let mut options = existing.to_vec();
    options.push(NEW_CATEGORY.to_string());

    let choice = inquire::Select::new(&format!("Category for \"{payee}\"?"), options).prompt()?;
    if choice == NEW_CATEGORY {
        Ok(inquire::Text::new("New category name:").prompt()?)
    } else {
        Ok(choice)
    }
}

fn import(path: &str) -> Result<()> {
    let mut store = storage::load()?;

    let mut transactions = engine::csv_parser::parse_csv(Path::new(path))?;
    engine::csv_parser::apply_rules(&mut transactions, &store.rules);
    let (categorized, uncategorized) = engine::csv_parser::partition_by_category(transactions);
    let categorized_count = categorized.len();
    let mut resolved = categorized;

    for mut tx in uncategorized {
        let category = prompt_category(&store.categories, &tx.payee)?;
        let save_rule = inquire::Confirm::new(&format!(
            "Save rule: payee containing \"{}\" -> \"{category}\"?",
            tx.payee
        ))
        .with_default(true)
        .prompt()?;
        if save_rule {
            store.rules.push(CategoryRule {
                keyword: tx.payee.clone(),
                target_category: category.clone(),
                is_exact_match: false,
            });
        }
        if !store.categories.contains(&category) {
            store.categories.push(category.clone());
        }
        tx.category = category;
        resolved.push(tx);
    }

    println!(
        "Imported {} transactions ({} auto-categorized, {} resolved manually)",
        resolved.len(),
        categorized_count,
        resolved.len() - categorized_count
    );
    store.transactions.extend(resolved);
    storage::save(&store)
}

fn export(format: &str) -> Result<()> {
    let store = storage::load()?;
    match format {
        "csv" => export_csv(&store),
        "json" => export_json(&store),
        other => bail!("unsupported export format: {other} (use csv or json)"),
    }
}

fn export_csv(store: &AppStore) -> Result<()> {
    let path = "clifi_export.csv";
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["date", "amount", "payee", "category", "notes"])?;
    for tx in &store.transactions {
        writer.write_record([
            tx.date.to_string(),
            tx.amount.to_string(),
            tx.payee.clone(),
            tx.category.clone(),
            tx.notes.clone().unwrap_or_default(),
        ])?;
    }
    writer.flush()?;
    println!("Exported {} transactions to {path}", store.transactions.len());
    Ok(())
}

fn export_json(store: &AppStore) -> Result<()> {
    let path = "clifi_export.json";
    std::fs::write(path, serde_json::to_string_pretty(&store.transactions)?)?;
    println!("Exported {} transactions to {path}", store.transactions.len());
    Ok(())
}
