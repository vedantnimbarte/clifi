use crate::models::AppStore;
use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::fs;
use std::path::{Path, PathBuf};

fn store_path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", "clifi").context("could not determine config directory")?;
    Ok(dirs.config_dir().join("store.json"))
}

pub fn load() -> Result<AppStore> {
    load_from(&store_path()?)
}

pub fn save(store: &AppStore) -> Result<()> {
    save_to(&store_path()?, store)
}

fn load_from(path: &Path) -> Result<AppStore> {
    if !path.exists() {
        return Ok(AppStore::default());
    }
    let data =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&data).with_context(|| format!("failed to parse {}", path.display()))
}

fn save_to(path: &Path, store: &AppStore) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let data = serde_json::to_string_pretty(store)?;
    fs::write(path, data).with_context(|| format!("failed to write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_save_and_load() {
        let path = std::env::temp_dir().join(format!("clifi_test_{}.json", std::process::id()));
        let mut store = AppStore::default();
        store.categories.push("Food".into());

        save_to(&path, &store).unwrap();
        let loaded = load_from(&path).unwrap();

        assert_eq!(loaded.categories, store.categories);
        fs::remove_file(&path).ok();
    }

    #[test]
    fn missing_file_returns_default() {
        let path = std::env::temp_dir().join(format!("clifi_missing_{}.json", std::process::id()));
        let loaded = load_from(&path).unwrap();
        assert!(loaded.transactions.is_empty());
    }
}
