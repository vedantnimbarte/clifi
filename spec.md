Here is the detailed specification document in raw Markdown format. You can easily copy and paste this into your project repository, such as a `docs/SPECIFICATIONS.md` file.

```markdown
# Technical Specifications: CLI-Fi

## 1. System Architecture Overview

**CLI-Fi** follows a strictly modular architecture separating the CLI argument parsing, the interactive Terminal User Interface (TUI), and the core financial logic. This ensures that headless commands (e.g., adding an expense directly from the shell) do not load the overhead of the UI components.

*   **Entry Layer:** Parses command-line arguments using `clap`. Routes execution to either headless modules or the TUI loop.
*   **Core Engine:** Handles CSV ingestion, rule matching, and time-series calculations independently of the UI.
*   **Storage Layer:** Manages serialization and deserialization of application state to a local JSON/SQLite file using `serde`.
*   **Presentation Layer (TUI):** Utilizes `ratatui` with `crossterm`. Follows a Component-based architecture (or Elm-like model) managing its own render state, separate from the core business logic.

---

## 2. Directory & Module Structure

Organize the `src/` directory to enforce separation of concerns:

```text
cli-fi/
├── Cargo.toml
└── src/
    ├── main.rs            # Application entry point, initialization, and routing
    ├── cli.rs             # Clap structs and CLI subcommand definitions
    ├── app.rs             # TUI state machine and primary event loop
    ├── ui/                # Ratatui rendering logic (Presentation)
    │   ├── mod.rs         # UI component registry
    │   ├── dashboard.rs   # Summary charts and metrics rendering
    │   ├── ledger.rs      # Transaction table and filtering views
    │   └── theme.rs       # Centralized color palettes and styling
    ├── models/            # Core data structures and traits
    │   ├── mod.rs
    │   ├── transaction.rs # Expense struct, UUIDs, Date logic
    │   └── rules.rs       # Auto-categorization rules
    ├── storage/           # File system interactions (Persistence)
    │   └── mod.rs         # JSON read/write operations
    └── engine/            # Business logic
        ├── mod.rs
        └── csv_parser.rs  # CSV ingestion and matching algorithms

```

---

## 3. Data Schemas & Models

### 3.1. Transaction Record

The foundational entity representing a single expense or income event.

```rust
use chrono::NaiveDate;
use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub date: NaiveDate,
    pub amount: f64,
    pub payee: String,
    pub category: String,
    pub notes: Option<String>,
}

```

### 3.2. Categorization Rule

Used by the ingestion engine to automatically assign categories based on substring matching.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryRule {
    /// The substring to search for in the payee description (e.g., "UBER")
    pub keyword: String,
    /// The category to automatically assign (e.g., "Transportation")
    pub target_category: String,
    /// Exact match or partial match flag
    pub is_exact_match: bool, 
}

```

### 3.3. Application State (Store)

The centralized data structure serialized to disk.

```rust
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AppStore {
    pub transactions: Vec<Transaction>,
    pub rules: Vec<CategoryRule>,
    pub categories: Vec<String>,
}

```

---

## 4. CLI Interface Design (`clap`)

The CLI dictates how the user interacts with the application before the TUI initializes.

```rust
use clap::{Parser, Subcommand};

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
        amount: Option<f64>,
        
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

```

---

## 5. TUI State Machine & Rendering

When the user invokes `clifi ui`, the application enters an alternate terminal screen, managed by `crossterm`.

### 5.1. TUI State Management

The UI state must be decoupled from the persisted data.

```rust
pub enum ActiveTab {
    Dashboard,
    Ledger,
    Settings,
}

pub struct AppState {
    pub active_tab: ActiveTab,
    pub search_query: String,
    pub is_searching: bool,
    /// Reference to the underlying data store
    pub store: AppStore, 
    /// Ratatui specific state (e.g., selected row in the ledger)
    pub table_state: ratatui::widgets::TableState,
}

```

### 5.2. Event Loop Architecture

1. **Draw Phase:** The `Terminal::draw` method is called. It passes the `AppState` to the layout engine, which orchestrates rendering the tabs, tables, and charts based on current state.
2. **Event Polling:** `crossterm::event::poll` listens for user input.
3. **Update Phase:** Keystrokes mutate the `AppState` (e.g., pressing `j` increments the `table_state` index).
4. **Loop:** Return to Step 1.

---

## 6. Data Ingestion Engine

The CSV parser must be resilient against varying bank formats.

### 6.1. Processing Pipeline

1. **Read Stream:** The `csv::Reader` consumes the target file.
2. **Column Mapping:** Because banks use different column headers (e.g., "Transaction Date" vs "Date"), the parser must identify the canonical columns for Date, Payee, and Amount.
3. **Rule Application:** Iterate through rows. For each row, scan the `payee` string against the `rules` vector in `AppStore`.
4. **Partitioning:** Split the stream into `Categorized` and `Uncategorized` vectors.
5. **Resolution:** If `Uncategorized` is not empty, suspend standard CLI execution and invoke `inquire` to prompt the user to manually classify the orphaned transactions.

---

## 7. Storage Mechanism

Data is stored locally to ensure maximum speed and offline capability.

* **File Path:** Utilizing the `directories` crate, data is stored in the standard OS configuration directory:
* **Linux/macOS:** `~/.config/clifi/store.json`
* **Windows:** `C:\Users\Username\AppData\Roaming\clifi\store.json`


* **I/O Strategy:** Because the dataset for personal finance is relatively small (typically <10,000 transactions a year), the entire `AppStore` is read into memory on startup, and flushed entirely to disk on modifications. For advanced usage later, this can be migrated to `rusqlite`.
* **Format:** Standard JSON via `serde_json`. It ensures users can inspect or manipulate their data with external tools (like `jq`) without needing `clifi` installed.

```

```
