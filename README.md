# CLI-Fi

A terminal-native personal finance and expense tracker, written in Rust. Log
expenses from the shell, import bank CSV statements with automatic
categorization, and browse a full-screen TUI dashboard — all without leaving
the terminal, with your data stored locally and never synced to the cloud.

## Features

- **Headless quick entry** — `clifi add -a 15.50 -c Food -d "Lunch"` logs an
  expense in one line, no UI required.
- **Interactive wizard** — run `clifi add` with no flags and it prompts for
  amount, description, and category (with a dropdown of existing categories).
- **CSV import with auto-categorization** — `clifi import statement.csv` maps
  varying bank column headers (`Date`/`Transaction Date`, `Payee`/`Merchant`,
  etc.) onto a canonical schema, applies your saved keyword → category rules,
  and interactively prompts you to categorize anything it doesn't recognize —
  optionally saving a new rule for next time.
- **TUI dashboard** (`clifi ui`) — a ratatui/crossterm interface with three
  tabs:
  - **Dashboard** — this month's total spend and a bar chart of top categories.
  - **Ledger** — a scrollable transaction table with live substring search
    and a cyclable date-range filter (All time / Last 30 days / Current
    month / This year).
  - **Settings** — a summary of configured categories and rules.
- **Export** — `clifi export --format csv|json` dumps the full transaction
  history for taxes, backups, or spreadsheets.
- **Local-first storage** — everything lives in a single JSON file on disk.
  No accounts, no network calls, no telemetry.

## Installation

Requires the [Rust toolchain](https://rustup.rs/) (edition 2024, so a
reasonably recent `rustc`/`cargo`).

```bash
git clone <this-repo-url>
cd clifi
cargo build --release
```

The compiled binary is at `target/release/clifi`. Optionally install it onto
your `PATH`:

```bash
cargo install --path .
```

## Usage

Run directly with `cargo run --` during development, or `clifi` once
installed.

### Launch the TUI dashboard

```bash
clifi ui
# or just:
clifi
```

**Keybindings:**

| Key(s)          | Action                              |
| --------------- | ------------------------------------ |
| `h` / `l` or ← / → | Switch tabs                       |
| `j` / `k` or ↓ / ↑ | Move selection in the ledger      |
| `/`             | Start a search filter (Enter/Esc to stop) |
| `t`             | Cycle the ledger's date-range filter |
| `q`             | Quit                                 |

### Add an expense

```bash
# Headless — all flags provided:
clifi add -a 15.50 -c Food -d "Lunch at Chipotle"

# Interactive — omit any/all flags and it prompts for the rest:
clifi add
```

### Import a bank CSV

```bash
clifi import ~/Downloads/statement.csv
```

The CSV must have recognizable date/payee/amount columns (common header
variants are matched automatically). Rows matching a saved rule are
categorized automatically; anything else triggers an interactive prompt to
pick (or create) a category, with the option to save it as a rule for future
imports.

### Export your data

```bash
clifi export --format csv    # -> clifi_export.csv
clifi export --format json   # -> clifi_export.json
```

## Data storage

All transactions, categories, and rules are stored as a single JSON file:

- **Linux/macOS:** `~/.config/clifi/store.json`
- **Windows:** `%APPDATA%\clifi\store.json`

The file is plain JSON, so it's easy to inspect, back up, or script against
with tools like `jq` — no database or `clifi` install required to read it.

## Development

```bash
cargo build          # compile
cargo test           # run the unit test suite
cargo run -- --help  # see all subcommands
```

### Project layout

```
src/
├── main.rs        # entry point, command dispatch
├── cli.rs         # clap subcommand definitions
├── app.rs         # TUI state machine and event loop
├── ui/            # ratatui rendering (dashboard, ledger, theme)
├── models/        # Transaction, CategoryRule, AppStore
├── storage/       # JSON persistence
└── engine/        # CSV ingestion and rule matching
```

See `spec.md` and `PRD.md` in this repo for the full technical spec and
product requirements this project was built against.

## Known limitations

- Search is case-insensitive substring matching, not true fuzzy search.
- CSV import expects a single signed amount column (no separate debit/credit
  column merging).
- The date filter cycles preset ranges (last 30 days / current month / this
  year); there's no arbitrary custom range or historical tax-year picker yet.
- No budget thresholds, recurring-expense detection, or multi-currency
  support — these are explicitly out of scope for now.

## License

MIT — see [LICENSE](./LICENSE).
