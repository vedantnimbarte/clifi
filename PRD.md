# Product Requirements Document (PRD): CLI-Fi

## 1. Product Overview
**CLI-Fi** is a lightning-fast, terminal-based personal finance and expense tracking application written entirely in Rust. It bridges the gap between raw command-line speed and rich visual analytics. Designed for developers and terminal power users, CLI-Fi allows users to manually log expenses via quick commands, ingest bank CSV statements, automatically categorize transactions, and visualize financial health through a Terminal User Interface (TUI).

## 2. Target Audience
* Software engineers, system administrators, and tech enthusiasts who prefer keyboard-centric workflows.
* Users who want total control and privacy over their financial data (stored locally, no cloud syncing).
* Individuals who find traditional web-based budgeting apps slow, bloated, or overly complex.

## 3. Core Features

### 3.1. Headless CLI Mode (Quick Entry)
* **Instant Logging:** Add expenses directly from the command line without launching the UI.
  * *Example:* `clifi add -a 15.50 -c "Food" -d "Lunch at Chipotle"`
* **Interactive Wizard:** Running `clifi add` without arguments launches an interactive step-by-step prompt (using the `inquire` crate) with dropdowns for categories.

### 3.2. Data Ingestion & Auto-Categorization
* **CSV Parsing:** Ingest standard bank/credit card CSV exports (`clifi import path/to/file.csv`).
* **Smart Rules Engine:** Maintain a local map of keywords to categories (e.g., "UBER" -> "Transportation"). The system automatically applies these rules during import.
* **Fallback Prompting:** For unrecognized transactions during a CSV import, the CLI pauses and interactively asks the user to assign a category, optionally saving the new rule for future imports.

### 3.3. Terminal User Interface (TUI) Dashboard
* **Visual Dashboard:** Launch a full-screen TUI using `clifi ui`.
* **Summary Metrics:** Display total monthly spending, remaining budget, and a breakdown by top categories.
* **Charts:** Render sparklines and bar charts to indicate daily or weekly spending trends directly in the terminal.
* **Keyboard Navigation:** Vim-style bindings (`h`, `j`, `k`, `l`) and arrow keys to navigate between tabs (Dashboard, Ledger, Import, Settings).

### 3.4. Transaction Ledger & Filtering
* **Scrollable Table:** View all transactions in a paginated or infinite-scroll ledger.
* **Fuzzy Search:** Type partial strings (e.g., "amz") to instantly filter transactions.
* **Temporal Filtering:** Filter by custom date ranges (e.g., "Last 30 days", "Current Month", "2023 Tax Year").

### 3.5. Data Management & Export
* **Local Storage:** All transactions, categories, and rules are serialized to a local file (e.g., `~/.config/clifi/data.json` or a local SQLite database).
* **Data Export:** Export filtered views or the entire database to a clean CSV or JSON file for tax software or external backups (`clifi export --format csv`).

## 4. Technical Architecture

### 4.1. Tech Stack (Rust Crates)
| Dependency | Purpose |
| :--- | :--- |
| `clap` | Command-line argument and subcommand parsing. |
| `ratatui` | Drawing the interactive TUI dashboard, charts, and tables. |
| `crossterm` | Terminal backend for managing raw mode and keyboard events. |
| `inquire` | Building rich, interactive terminal prompts and dropdowns. |
| `serde` & `serde_json` | Serializing/deserializing Rust structs to local JSON storage. |
| `csv` | Robust reading and writing of CSV files. |
| `chrono` | Parsing dates and handling time-series filtering. |
| `uuid` | Generating unique identifiers for transactions. |

### 4.2. Core Data Models
**Transaction Record**
* `id`: UUID (String)
* `date`: NaiveDate (Chrono)
* `amount`: f64 (or Decimal for precision)
* `payee/description`: String
* `category`: String (or Enum)

**Categorization Rule**
* `keyword`: String (e.g., "STARBUCKS")
* `target_category`: String (e.g., "Dining")

## 5. Primary User Flows

### 5.1. The Daily Check-in
1. User opens terminal.
2. User runs `clifi ui`.
3. TUI loads instantly, displaying the current month's spending bar chart and top categories.
4. User presses `q` to exit and return to the shell.

### 5.2. Monthly Reconciliation
1. User downloads their monthly credit card CSV to `~/Downloads/statement.csv`.
2. User runs `clifi import ~/Downloads/statement.csv`.
3. CLI-Fi reads the file and categorizes known transactions automatically.
4. CLI-Fi prompts the user for 3 unrecognized transactions. User selects categories via arrow keys.
5. Import completes, and the data is securely saved to `~/.config/clifi/data.json`.

## 6. Future Scope (Phase 2)
* **Budget Thresholds:** Visual warnings (red text) if spending in a category exceeds a monthly limit.
* **Recurring Expense Detection:** Flag identical charges that occur monthly to spot forgotten subscriptions.
* **Multi-Currency Support:** Ability to track expenses in different currencies with basic conversion rates.