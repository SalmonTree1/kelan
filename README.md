<a id="readme-top"></a>

<div align="center">
  <h1>kelan</h1>

  <p>
    <strong>A scriptable CLI journal and weekly vision board for absolute simplicity.</strong>
  </p>

  <p>
    <a href="[https://github.com/SalmonTree1/kelan/releases](https://github.com/SalmonTree1/kelan/releases)">Releases</a>
  </p>
</div>

## Overview & Why

`kelan` stores daily notes, a weekly vision board, and calendar stats as plain text files in `~/notes` (or `NOTES_DIR`), prioritizing zero interactive TUI/modal workflows and predictable shell-script output.

* **Target audience:** Keyboard-driven developers, students, and terminal users who want fast, scriptable plain-text journaling and a simple welcome anchor.
* **Core constraint:** Zero interactive terminal UIs or modal workflows; one-shot invocations, `---` dividers, and sentence-case output.
* **Non-goals:**
* Full-screen TUIs, curses/ratatui interfaces, or embedded editors.
* Cloud sync, databases, multi-user accounts, or AI-generated summaries/tagging.
* Complex markdown engines, rich formatting, or plugin ecosystems.
* Heavy cross-platform path abstractions before the core CLI spec stabilizes (currently assumes Unix-style `HOME` fallback when `NOTES_DIR` is unset).



## Key Features

* **Welcome screen (`kelan` / `kelan welcome`):** Prints the ASCII banner and reads `weekly.txt` without modifying files.
* **Read notes (`kelan read [file_name]`):** Prints a note from the notes directory, defaulting to `YYYY-MM-DD.txt`.
* **Append notes (`kelan append [text...]`):** Appends text to today's note, or reads multi-line input from stdin until `done`.
* **Weekly vision board (`kelan weekly [text...]`):** Replaces `weekly.txt`, or reads multi-line input from stdin until `done`.
* **List notes (`kelan list`):** Lists sorted file names in the notes directory.
* **Stats & calendar (`kelan stats [file_name]`):** Prints the first entry name, total entry count, and current month calendar.

## Quick Start

> **Prerequisites:** `rustc` and `cargo` `1.85.0+` (Rust `2024` edition), plus network access to fetch dependencies (`chrono = "0.4"`).

```bash
git clone https://github.com/SalmonTree1/kelan.git
cd kelan
cargo run -- help

```

## Installation

### Download Release Binary (Linux x86_64)

1. Download `kelan-v0.1.0-linux-x86_64.tar.gz` from `[https://github.com/SalmonTree1/kelan/releases/download/v0.1.0/kelan-v0.1.0-linux-x86_64.tar.gz](https://github.com/SalmonTree1/kelan/releases/download/v0.1.0/kelan-v0.1.0-linux-x86_64.tar.gz)`.
2. Extract and move it to a directory on your `PATH`:

```bash
tar -xzf kelan-v0.1.0-linux-x86_64.tar.gz
chmod +x kelan
sudo mv kelan /usr/local/bin/

```

### Install From Git Tag via Cargo

```bash
cargo install --git https://github.com/SalmonTree1/kelan.git --tag v0.1.0

```

## Usage

| Command | Behavior |
| --- | --- |
| `kelan` | Show the welcome screen and weekly vision board. |
| `kelan read [file_name]` | Print a note from the notes directory (defaults to today's `YYYY-MM-DD.txt`). |
| `kelan append [text...]` | Append to today's note (multi-line stdin mode if omitted; `done` to finish). |
| `kelan weekly [text...]` | Set or replace `weekly.txt` (multi-line stdin mode if omitted; `done` to finish). |
| `kelan list` | List note file names in the notes directory. |
| `kelan stats [file_name]` | Show the first entry, total entries, and current month calendar. |
| `kelan help` / `-h` / `--help` | Show usage help. |

```bash
kelan
kelan read
kelan append "Finished math problem set."
kelan weekly "Focus on exam prep."
kelan list
kelan stats
kelan help

```

### Edge Cases

* Missing `NOTES_DIR` and `HOME`: `notes_dir()` returns an error if neither is set.
* `stats` optional argument: `Config::build` accepts an optional positional argument into `file_path`, but `run()` intentionally ignores it and always reports directory-wide stats and the current month calendar.

## Configuration & Environment Variables

| Variable | Required | Default | Purpose |
| --- | --- | --- | --- |
| `NOTES_DIR` | No | `$HOME/notes` | Directory containing `weekly.txt` and `YYYY-MM-DD.txt` notes. |
| `HOME` | Conditional (when `NOTES_DIR` is unset) | — | Base path used to resolve `$HOME/notes`. |

## Architecture & Project Structure

```text
.
├── Cargo.toml
├── README.md
├── TIL.md
└── src/
    ├── lib.rs
    └── main.rs

```

* **Data flow:** `src/main.rs` parses `env::args()` via `Config::build` and delegates execution to `kelan::run`, reading and writing plain text files under `NOTES_DIR` or `$HOME/notes`.

## Development, Testing & Quality

```bash
cargo build
cargo test

```

No unit or integration test files are currently present in the repository.

## Roadmap & Known Limitations

* **`stats` argument is a no-op:** Passing a file name to `kelan stats` does not filter output to a single note.
* **No automated tests:** There are currently no tests in `src/`.
* **Unix-oriented path handling:** Relies on `HOME` fallback and `/` path formatting when `NOTES_DIR` is unset.