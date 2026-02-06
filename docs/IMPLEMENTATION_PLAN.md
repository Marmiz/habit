# Habit Tracker - TDD Implementation Plan

## Overview
Build a minimal CLI habit tracker in Rust using TDD principles. Each step: write test, watch fail, implement minimal code to pass.

---

## Step 1: LogEntry struct + serialization
- **Test**: deserialize/serialize JSON correctly
- **Test**: LogEntry has id, timestamp, description, category
- **Implement**: `#[derive(Serialize, Deserialize)]` struct

## Step 2: File storage layer
- **Test**: `load_logs()` returns empty vec when file doesn't exist
- **Test**: `save_logs()` writes to disk and can be read back
- **Test**: `load_logs()` reads existing file
- **Implement**: read-modify-write functions

## Step 3: Log command
- **Test**: `log_entry(desc, category)` creates entry with current timestamp
- **Test**: entry gets a unique ID
- **Test**: logging twice appends both
- **Implement**: create LogEntry, call save_logs()

## Step 4: List command
- **Test**: `list_logs()` returns all entries sorted by date descending
- **Test**: empty log returns empty vec
- **Implement**: load and sort

## Step 5: Stats command (streak)
- **Test**: `streak_for_category(cat)` counts consecutive days
- **Test**: break in dates resets streak
- **Implement**: iterate logs, count consecutive

## Step 6: Clap integration
- **Test**: CLI parses `log "desc" --category work` correctly
- **Test**: CLI parses `list` and `stats --category work`
- **Implement**: main() pattern matches on Commands

## Step 7: Output formatting
- **Test**: `format_log()` outputs readable text
- **Test**: `format_stats()` shows streak, count, etc.
- **Implement**: pretty printing

---

## Tech Stack
- **Serialization**: serde + serde_json
- **CLI**: Clap (with derive macros)
- **Storage**: JSON file (read-modify-write), upgrade to SQLite later if needed
- **Testing**: Built-in `#[cfg(test)]` modules, use `tempfile` crate for filesystem mocking

## Data Structure
```rust
#[derive(Serialize, Deserialize)]
struct LogEntry {
    id: String,           // UUID
    timestamp: String,    // ISO 8601
    date: String,         // YYYY-MM-DD
    description: String,
    category: String,
}
```

## Key Principles
- One step at a time—write test first
- Keep implementation minimal until tests pass
- Use temporary directories for file I/O tests
- Focus on shipping before optimizing
