# Log Analyzer

A high-performance, dual-interface (CLI and TUI) log analysis tool written in Rust. This application allows you to thoroughly parse, analyze, search, and monitor log files using either a rich interactive terminal UI or standard command-line arguments.

Currently configured to parse and analyze `Zookeeper_2k.log`.

## 🚀 Features

- **Rich Terminal User Interface (TUI):** Built with `ratatui` and `crossterm`, providing a seamless and highly interactive visual dashboard.
- **Fast CLI Mode:** Powered by `clap`, allowing you to bypass the GUI and run specific analytical commands directly for scripting or fast checks.
- **Log Parsing:** Automatically parses raw logs into structured `LogEntry` models containing Timestamps, Levels, Contexts, and Messages.
- **Log Statistics:** Calculate total logs processed, overall error percentage rates, level breakdowns, and the top most frequent messages.
- **Search & Filter:**
  - Case-insensitive keyword searching.
  - Level-based filtering (ERROR, WARN, INFO, DEBUG).
  - Real-time indexing with scrolling and pagination!
- **Top Errors:** Instantly aggregates and sorts your top 10 most common error occurrences.
- **Live Monitor:** (Experimental) Tail the end of a log file in real-time.

## 🛠️ Installation & Setup

Ensure you have [Rust and Cargo](https://rustup.rs/) installed, then clone the repository.

```bash
# Navigate to the project directory
cd log-analyzer

# Build the project
cargo build --release
```

## 💻 Usage

### 1. TUI Mode (Interactive)

To launch the interactive Terminal User Interface, simply run the application without any arguments:

```bash
cargo run
```

**TUI Controls:**

- `Up` / `Down`: Navigate menu items or scroll through search/filter results.
- `PageUp` / `PageDown`: Scroll through results 10 lines at a time.
- `Enter`: Select an option.
- `Esc`: Go back to the main menu or exit a view.
- `Tab`: Toggle between 'Level' and 'Keyword' modes in the Filter Logs view.
- `Backspace` / `Typing`: Enter search terms dynamically in text input buffers.

### 2. CLI Mode (Command Line)

To execute analytical commands directly from the terminal, pass the desired subcommand:

```bash
# Count logs by severity level
cargo run -- count

# Search for a specific term (e.g., "failed")
cargo run -- search "failed"

# Filter logs by level or keyword
cargo run -- filter --level error
cargo run -- filter --keyword connection

# Generate and print log statistics
cargo run -- stats

# Retrieve the top occurring errors
cargo run -- toperrors

# Run the live tail monitor
cargo run -- monitor
```

## 🏗️ Project Structure

```text
src/
├── app.rs               # TUI Application state management
├── input.rs             # TUI keystroke handling and routing
├── main.rs              # Entry point and CLI/TUI routing
├── ui.rs                # Ratatui visual rendering logic
├── commands/            # Core business logic for features
│   ├── count.rs
│   ├── filter.rs
│   ├── monitor.rs
│   ├── search.rs
│   └── top_errors.rs
├── models/              # Data structures
│   ├── entry.rs         # LogEntry definition
│   └── stats.rs         # LogStats definition
└── parser/              # File I/O and text parsing
    ├── log_parser.rs    # Converts raw text to LogEntry structs
    └── statistics.rs    # Mathematical stats aggregation
```
