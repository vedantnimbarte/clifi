mod app;
mod cli;
mod engine;
mod models;
mod storage;
mod ui;

use anyhow::{bail, Result};
use clap::Parser;
use cli::{Cli, Commands, RulesAction};
use models::{format_money, CategoryRule, Transaction, BASE_CURRENCY};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        // No subcommand defaults to launching the dashboard (PRD flow 5.1).
        Some(Commands::Ui) | None => app::run(storage::load()?)?,
        Some(Commands::Add { amount, category, desc, currency, date }) => {
            add(amount, category, desc, currency, date)?
        }
        Some(Commands::List) => list()?,
        Some(Commands::Import { path, category }) => import(&path, category)?,
        Some(Commands::Export { format, category }) => export(&format, category)?,
        Some(Commands::Budget { category, limit }) => budget(category, limit)?,
        Some(Commands::Rate { currency, rate }) => set_rate(currency, rate)?,
        Some(Commands::Rules { action }) => rules(action)?,
        Some(Commands::Recurring) => recurring()?,
    }
    Ok(())
}

fn add(
    amount: Option<Decimal>,
    category: Option<String>,
    desc: Option<String>,
    currency: Option<String>,
    date: Option<chrono::NaiveDate>,
) -> Result<()> {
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

    let date = date.unwrap_or_else(|| chrono::Local::now().date_naive());
    // `add` records expenses; store as negative so income (positive, from CSV
    // deposits) stays distinct and spend totals stay correct.
    let mut tx = Transaction::new(date, -amount.abs(), desc, category);
    if let Some(currency) = currency {
        tx.currency = currency.to_uppercase();
    }
    let shown = if tx.currency == BASE_CURRENCY {
        format_money(amount.abs())
    } else {
        format!("{} {}", amount.abs(), tx.currency)
    };
    println!("Added {shown} ({}) [{}] on {}", tx.payee, tx.category, tx.date);
    store.transactions.push(tx);
    storage::save(&store)
}

fn list() -> Result<()> {
    let store = storage::load()?;
    if store.transactions.is_empty() {
        println!("No transactions");
        return Ok(());
    }
    for t in &store.transactions {
        let amount = if t.currency == BASE_CURRENCY {
            format_money(t.amount)
        } else {
            format!("{} {}", t.amount, t.currency)
        };
        println!("{}  {amount:>16}  {}  [{}]", t.date, t.payee, t.category);
    }
    Ok(())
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

fn import(path: &str, category: Option<String>) -> Result<()> {
    let mut store = storage::load()?;

    let mut transactions = engine::csv_parser::parse_csv(Path::new(path))?;
    if let Some(category) = category {
        for tx in &mut transactions {
            tx.category = category.clone();
        }
        if !store.categories.contains(&category) {
            store.categories.push(category.clone());
        }
        println!("Imported {} transactions into \"{category}\"", transactions.len());
        store.transactions.extend(transactions);
        return storage::save(&store);
    }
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

fn export(format: &str, category: Option<String>) -> Result<()> {
    let store = storage::load()?;
    let transactions: Vec<&Transaction> = store
        .transactions
        .iter()
        .filter(|t| category.as_ref().is_none_or(|c| t.category.eq_ignore_ascii_case(c)))
        .collect();

    match format {
        "csv" => export_csv(&transactions),
        "json" => export_json(&transactions),
        other => bail!("unsupported export format: {other} (use csv or json)"),
    }
}

fn export_csv(transactions: &[&Transaction]) -> Result<()> {
    let path = "clifi_export.csv";
    write_transactions_csv(transactions, path)?;
    println!("Exported {} transactions to {path}", transactions.len());
    Ok(())
}

/// Shared by the headless `export` command and the TUI's `e` (export
/// filtered view) key.
pub(crate) fn write_transactions_csv(transactions: &[&Transaction], path: &str) -> Result<()> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["date", "amount", "currency", "payee", "category", "notes"])?;
    for tx in transactions {
        writer.write_record([
            tx.date.to_string(),
            tx.amount.to_string(),
            tx.currency.clone(),
            tx.payee.clone(),
            tx.category.clone(),
            tx.notes.clone().unwrap_or_default(),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn export_json(transactions: &[&Transaction]) -> Result<()> {
    let path = "clifi_export.json";
    std::fs::write(path, serde_json::to_string_pretty(transactions)?)?;
    println!("Exported {} transactions to {path}", transactions.len());
    Ok(())
}

fn budget(category: String, limit: Option<Decimal>) -> Result<()> {
    let mut store = storage::load()?;
    match limit {
        Some(limit) => {
            store.budgets.insert(category.clone(), limit);
            println!("Set monthly budget for {category}: {limit}");
        }
        None => {
            if store.budgets.remove(&category).is_some() {
                println!("Cleared budget for {category}");
            } else {
                println!("No budget was set for {category}");
            }
        }
    }
    storage::save(&store)
}

fn set_rate(currency: String, rate: Decimal) -> Result<()> {
    let mut store = storage::load()?;
    let currency = currency.to_uppercase();
    store.exchange_rates.insert(currency.clone(), rate);
    println!("1 {currency} = {rate} {BASE_CURRENCY}");
    storage::save(&store)
}

fn rules(action: RulesAction) -> Result<()> {
    let mut store = storage::load()?;
    match action {
        RulesAction::List => {
            if store.rules.is_empty() {
                println!("No rules configured");
            }
            for r in &store.rules {
                let kind = if r.is_exact_match { "exact" } else { "contains" };
                println!("{} -> {} ({kind})", r.keyword, r.target_category);
            }
            return Ok(());
        }
        RulesAction::Add { keyword, category, exact } => {
            println!("Added rule: {keyword} -> {category}");
            store.rules.push(CategoryRule {
                keyword,
                target_category: category,
                is_exact_match: exact,
            });
        }
        RulesAction::Remove { keyword } => {
            let before = store.rules.len();
            store.rules.retain(|r| !r.keyword.eq_ignore_ascii_case(&keyword));
            if store.rules.len() == before {
                println!("No rule found for keyword \"{keyword}\"");
            } else {
                println!("Removed rule for \"{keyword}\"");
            }
        }
    }
    storage::save(&store)
}

fn recurring() -> Result<()> {
    let store = storage::load()?;
    let charges = engine::recurring::detect_recurring(&store.transactions);
    if charges.is_empty() {
        println!("No recurring charges detected");
        return Ok(());
    }
    println!("Possible recurring charges (seen in 2+ months):");
    for c in charges {
        println!("  {} - {} ({} months)", c.payee, c.amount, c.months_seen);
    }
    Ok(())
}
