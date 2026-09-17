# CLI-Fi

A terminal-native personal finance and expense tracker, written in Rust. Log
expenses from the shell, import bank CSV statements with automatic
categorization, and browse a full-screen TUI dashboard — all without leaving
the terminal, with your data stored locally and never synced to the cloud.

## Features

- **Headless quick entry** — `clifi add -a 15.50 -c Food -d "Lunch"` logs an
  expense in one line, no UI required. Add `--currency EUR` (etc.) for
  non-INR expenses.
- **Interactive wizard** — run `clifi add` with no flags and it prompts for
  amount, description, and category (with a dropdown of existing categories).
- **CSV import with auto-categorization** — `clifi import statement.csv` maps
  varying bank column headers (`Date`/`Transaction Date`, `Payee`/`Merchant`,
  etc.) onto a canonical schema — including statements with separate
  Debit/Credit columns instead of one signed Amount column. Rows matching a
  saved rule are categorized automatically; anything else triggers an
  interactive prompt to pick (or create) a category, with the option to save
  it as a rule for future imports.
- **Rules management** — `clifi rules list|add|remove` manages
  auto-categorization rules directly, not just implicitly during import.
- **Budgets** — `clifi budget <category> <limit>` sets a monthly spending cap
  per category; the dashboard warns in red when you go over.
- **Multi-currency** — `clifi rate <currency> <rate>` records an exchange
  rate to INR so transactions in different currencies aggregate correctly on
  the dashboard.
- **Recurring-charge detection** — `clifi recurring` (and a preview in the
  TUI Settings tab) flags payee+amount pairs seen across 2+ months as
  possible forgotten subscriptions.
- **TUI dashboard** (`clifi ui`) — a ratatui/crossterm interface with three
  tabs:
  - **Dashboard** — this month's total spend, remaining budget (red if over),
    a 14-day daily-spend sparkline, and a bar chart of top categories
    (over-budget categories highlighted in red).
  - **Ledger** — a scrollable transaction table with fuzzy search and a
    cyclable date-range filter (All time / Last 30 days / Current month /
    Tax year — `[`/`]` step to earlier/later years). Press `e` to export the
    current filtered view to CSV.
  - **Settings** — categories, rules, budgets, exchange rates, and a
    recurring-charge preview.
- **Export** — `clifi export --format csv|json [--category X]` dumps the
  full transaction history, or just one category, for taxes, backups, or
  spreadsheets. The TUI's `e` key exports whatever's currently filtered in
  the Ledger.
- **Local-first storage** — everything lives in a single JSON file on disk.
  No accounts, no network calls, no telemetry.

## Installation

One line — downloads a prebuilt binary (Linux x86_64, macOS Intel & Apple
Silicon) into `~/.local/bin`:

```bash
curl -fsSL https://raw.githubusercontent.com/vedantnimbarte/clifi/main/install.sh | sh
```

No Rust toolchain needed. Set `CLIFI_INSTALL_DIR` to install elsewhere, or
`CLIFI_VERSION=v0.1.0` to pin a version.

### From source

Requires the [Rust toolchain](https://rustup.rs/) (edition 2024):

```bash
cargo install --git https://github.com/vedantnimbarte/clifi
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
| `/`             | Start a fuzzy search filter (Enter/Esc to stop) |
| `t`             | Cycle the ledger's date-range filter |
| `[` / `]`       | Step to the previous/next tax year (while filter is on a year) |
| `e`             | Export the ledger's current filtered view to CSV |
| `d`             | Delete the selected transaction (press `y` to confirm) |
| `q`             | Quit                                 |

### Add an expense

```bash
# Headless — all flags provided:
clifi add -a 15.50 -c Food -d "Lunch at Chipotle"

# With a non-INR currency:
clifi add -a 20.00 -c Travel -d "Paris dinner" --currency EUR

# Backdated (defaults to today):
clifi add -a 9.00 -c Food -d "Coffee" --date 2026-07-05

# Interactive — omit any/all flags and it prompts for the rest:
clifi add
```

`add` records expenses, which are stored as negative amounts (money out);
income (positive amounts) only enters via CSV imports of deposit/credit rows.
Spending totals, budgets, the sparkline, and recurring detection count only
money-out, so income is never tallied as spend.

List everything from the shell without the TUI:

```bash
clifi list
```

### Import a bank CSV

```bash
clifi import ~/Downloads/statement.csv
```

The CSV must have recognizable date/payee columns and either a single Amount
column or separate Debit/Credit columns (common header variants for all of
these are matched automatically). Rows matching a saved rule are categorized
automatically; anything else triggers an interactive prompt to pick (or
create) a category, with the option to save it as a rule for future imports.

To skip the prompts and file every row under one category:

```bash
clifi import ~/Downloads/statement.csv --category Bank
```

### Manage rules, budgets, and exchange rates

```bash
clifi rules list
clifi rules add UBER Transportation
clifi rules add "STARBUCKS #221" Dining --exact   # exact match instead of substring
clifi rules remove UBER

clifi budget Food 400        # monthly cap for a category
clifi budget Food            # (no limit) clears the budget

clifi rate EUR 95.50         # 1 EUR = 95.50 INR, used to convert dashboard totals
```

### Find recurring charges

```bash
clifi recurring
```

Flags payee+amount pairs seen in 2+ distinct months — a lightweight way to
spot forgotten subscriptions.

### Export your data

```bash
clifi export --format csv                     # -> clifi_export.csv, everything
clifi export --format json                    # -> clifi_export.json, everything
clifi export --format csv --category Food     # only the Food category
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
└── engine/        # CSV ingestion, rule matching, recurring-charge detection
```

See `spec.md` and `PRD.md` in this repo for the full technical spec and
product requirements this project was built against.

## Known limitations

- Recurring-charge detection is a simple heuristic (same payee+amount in 2+
  distinct months, not required to be consecutive) — it can flag a
  twice-a-year charge as "recurring."
- Exchange rates are entered manually (`clifi rate`); there's no live rate
  lookup.
- Adding and importing happen from the shell, not inside the TUI (the TUI can
  view, filter, export, and delete). This keeps the interactive `add`/`import`
  prompts out of the render loop.

## License

MIT — see [LICENSE](./LICENSE).
