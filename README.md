# habit

A minimal CLI habit tracker that stays out of the way.

Favors simplicity (for now) over cleverness. Stores everything as JSON in `~/.habit/logs.json`.

## Installation

Clone the repo and build it:

```bash
git clone <your-repo-url>
cd habit
cargo build --release
```

Add it to your PATH or create an alias in your shell:

```bash
alias habit="~/path/to/habit/target/release/habit"
```

## Usage

Log a habit entry:

```bash
habit log "Did 30 minutes of yoga" --category health
habit log "Shipped feature X" --category work
```

View all recent logs:

```bash
habit list
```

See your stats:

```bash
habit stats
habit stats --category health
```

## Data

Everything is stored in JSON at `~/.habit/logs.json`. Each entry includes:

- A timestamp
- The date
- Your description
- A category

That's it. No database. No fancy UI. Just your habits in plain text.
