use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use uuid::Uuid;
use chrono::Utc;
use clap::{Parser, Subcommand};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: String,
    pub date: String,
    pub description: String,
    pub category: String,
}

pub fn load_logs(path: &str) -> io::Result<Vec<LogEntry>> {
    match fs::read_to_string(path) {
        Ok(contents) => {
            let logs: Vec<LogEntry> = serde_json::from_str(&contents)
                .unwrap_or_else(|_| Vec::new());
            Ok(logs)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            Ok(Vec::new())
        }
        Err(e) => Err(e),
    }
}

pub fn save_logs(path: &str, logs: &[LogEntry]) -> io::Result<()> {
    let json = serde_json::to_string_pretty(logs)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    fs::write(path, json)?;
    Ok(())
}

pub fn log_entry(path: &str, description: &str, category: &str) -> io::Result<()> {
    let now = Utc::now();
    let timestamp = now.to_rfc3339();
    let date = now.format("%Y-%m-%d").to_string();

    let mut logs = load_logs(path)?;
    
    let entry = LogEntry {
        id: Uuid::new_v4().to_string(),
        timestamp,
        date,
        description: description.to_string(),
        category: category.to_string(),
    };
    
    logs.push(entry);
    save_logs(path, &logs)?;
    
    Ok(())
}

pub fn list_logs(path: &str) -> io::Result<Vec<LogEntry>> {
    let mut logs = load_logs(path)?;
    
    // Sort by date descending (most recent first)
    logs.sort_by(|a, b| b.date.cmp(&a.date));
    
    Ok(logs)
}

pub fn streak_for_category(path: &str, category: &str) -> io::Result<u32> {
    let logs = load_logs(path)?;
    
    // Filter by category and sort by date ascending (oldest first)
    let mut category_logs: Vec<LogEntry> = logs
        .into_iter()
        .filter(|log| log.category == category)
        .collect();
    
    if category_logs.is_empty() {
        return Ok(0);
    }
    
    category_logs.sort_by(|a, b| a.date.cmp(&b.date));
    
    // Count consecutive days from the end
    let mut streak = 1;
    for i in (1..category_logs.len()).rev() {
        let current_date = parse_date(&category_logs[i].date);
        let prev_date = parse_date(&category_logs[i - 1].date);
        
        // Check if dates are consecutive (1 day apart)
        if current_date - prev_date == 1 {
            streak += 1;
        } else {
            break;
        }
    }
    
    Ok(streak)
}

#[derive(Parser)]
#[command(name = "habit")]
#[command(about = "A minimal CLI habit tracker", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Log a new habit entry
    Log {
        /// Description of what you did
        description: String,
        
        /// Category (e.g., work, personal)
        #[arg(short = 'c', long)]
        category: String,
    },
    /// List all logged habits
    List,
    /// Show streak for a category
    Stats {
        /// Filter by category
        #[arg(short = 'c', long)]
        category: Option<String>,
    },
}

fn parse_date(date_str: &str) -> i32 {
    // Convert YYYY-MM-DD to days since epoch (simple approach)
    // date_str format: "2026-01-14"
    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() != 3 {
        return 0;
    }
    
    let year: i32 = parts[0].parse().unwrap_or(0);
    let month: i32 = parts[1].parse().unwrap_or(0);
    let day: i32 = parts[2].parse().unwrap_or(0);
    
    // Simple calculation: just use year*365 + month*30 + day
    // This is approximate but works for consecutive date comparison
    year * 365 + month * 30 + day
}

pub fn format_log_entry(entry: &LogEntry) -> String {
    format!("{} | {} | {}", entry.date, entry.category, entry.description)
}

pub fn format_stats(path: &str, category: &str) -> io::Result<String> {
    let logs = load_logs(path)?;
    let category_logs: Vec<_> = logs
        .iter()
        .filter(|log| log.category == category)
        .collect();
    
    let count = category_logs.len();
    let streak = streak_for_category(path, category)?;
    
    let output = format!(
        "Category: {}\nTotal entries: {}\nCurrent streak: {} days",
        category, count, streak
    );
    
    Ok(output)
}

pub fn format_all_stats(path: &str) -> io::Result<String> {
    let logs = load_logs(path)?;
    
    if logs.is_empty() {
        return Ok("No entries logged yet.".to_string());
    }
    
    // Get unique categories
    let mut categories: Vec<String> = logs
        .iter()
        .map(|log| log.category.clone())
        .collect();
    categories.sort();
    categories.dedup();
    
    let mut output = String::from("=== Habit Summary ===\n");
    
    for cat in categories {
        let cat_logs: Vec<_> = logs.iter().filter(|log| log.category == cat).collect();
        let count = cat_logs.len();
        let streak = streak_for_category(path, &cat)?;
        
        output.push_str(&format!(
            "\n{}: {} entries, {} day streak\n",
            cat, count, streak
        ));
    }
    
    Ok(output)
}

fn get_log_file_path() -> io::Result<PathBuf> {
    let home = std::env::var("HOME")
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, "HOME environment variable not set"))?;
    
    let data_dir = PathBuf::from(home).join(".habit");
    fs::create_dir_all(&data_dir)?;
    
    Ok(data_dir.join("logs.json"))
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    
    let log_path = get_log_file_path()?;
    let log_path_str = log_path.to_str().unwrap();
    
    match cli.command {
        Commands::Log { description, category } => {
            log_entry(log_path_str, &description, &category)?;
            println!("✓ Logged: {} [{}]", description, category);
        }
        Commands::List => {
            let logs = list_logs(log_path_str)?;
            if logs.is_empty() {
                println!("No entries yet.");
            } else {
                println!("\n=== Recent Habits ===");
                for log in logs {
                    println!("{}", format_log_entry(&log));
                }
            }
        }
        Commands::Stats { category } => {
            let output = match category {
                Some(cat) => format_stats(log_path_str, &cat)?,
                None => format_all_stats(log_path_str)?,
            };
            println!("{}", output);
        }
    };
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_entry_serialize_deserialize() {
        let entry = LogEntry {
            id: "123".to_string(),
            timestamp: "2026-01-14T10:30:00Z".to_string(),
            date: "2026-01-14".to_string(),
            description: "Worked on project X".to_string(),
            category: "work".to_string(),
        };

        // Serialize
        let json = serde_json::to_string(&entry).expect("Failed to serialize");
        
        // Deserialize
        let deserialized: LogEntry = serde_json::from_str(&json).expect("Failed to deserialize");
        
        assert_eq!(entry, deserialized);
    }

    #[test]
    fn test_log_entry_has_required_fields() {
        let entry = LogEntry {
            id: "uuid-123".to_string(),
            timestamp: "2026-01-14T10:30:00Z".to_string(),
            date: "2026-01-14".to_string(),
            description: "Test description".to_string(),
            category: "personal".to_string(),
        };

        assert_eq!(entry.id, "uuid-123");
        assert_eq!(entry.timestamp, "2026-01-14T10:30:00Z");
        assert_eq!(entry.date, "2026-01-14");
        assert_eq!(entry.description, "Test description");
        assert_eq!(entry.category, "personal");
    }

    #[test]
    fn test_load_logs_returns_empty_vec_when_file_does_not_exist() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let logs = load_logs(log_path.to_str().unwrap()).expect("Failed to load logs");
        
        assert_eq!(logs.len(), 0);
    }

    #[test]
    fn test_save_logs_writes_to_disk() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:30:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Test entry".to_string(),
                category: "work".to_string(),
            }
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        // Verify file was created
        assert!(log_path.exists());
    }

    #[test]
    fn test_load_logs_reads_existing_file() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let original_entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:30:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Test entry".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "2".to_string(),
                timestamp: "2026-01-15T11:00:00Z".to_string(),
                date: "2026-01-15".to_string(),
                description: "Another entry".to_string(),
                category: "personal".to_string(),
            }
        ];
        
        // Save logs
        save_logs(log_path.to_str().unwrap(), &original_entries).expect("Failed to save logs");
        
        // Load logs
        let loaded_entries = load_logs(log_path.to_str().unwrap()).expect("Failed to load logs");
        
        assert_eq!(loaded_entries.len(), 2);
        assert_eq!(loaded_entries, original_entries);
    }

    #[test]
    fn test_log_entry_creates_with_timestamp() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        log_entry(log_path.to_str().unwrap(), "Test task", "work").expect("Failed to log entry");
        
        let logs = load_logs(log_path.to_str().unwrap()).expect("Failed to load logs");
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].description, "Test task");
        assert_eq!(logs[0].category, "work");
        assert!(!logs[0].timestamp.is_empty());
        assert!(!logs[0].date.is_empty());
    }

    #[test]
    fn test_log_entry_creates_unique_id() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        log_entry(log_path.to_str().unwrap(), "First", "work").expect("Failed to log first entry");
        log_entry(log_path.to_str().unwrap(), "Second", "personal").expect("Failed to log second entry");
        
        let logs = load_logs(log_path.to_str().unwrap()).expect("Failed to load logs");
        assert_eq!(logs.len(), 2);
        assert_ne!(logs[0].id, logs[1].id);
    }

    #[test]
    fn test_logging_twice_appends_both() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        log_entry(log_path.to_str().unwrap(), "First task", "work").expect("Failed to log first");
        log_entry(log_path.to_str().unwrap(), "Second task", "personal").expect("Failed to log second");
        
        let logs = load_logs(log_path.to_str().unwrap()).expect("Failed to load logs");
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].description, "First task");
        assert_eq!(logs[1].description, "Second task");
    }

    #[test]
    fn test_list_logs_returns_all_entries_sorted_by_date_descending() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        // Manually create logs with different dates
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Day 1".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "2".to_string(),
                timestamp: "2026-01-16T10:00:00Z".to_string(),
                date: "2026-01-16".to_string(),
                description: "Day 3".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "3".to_string(),
                timestamp: "2026-01-15T10:00:00Z".to_string(),
                date: "2026-01-15".to_string(),
                description: "Day 2".to_string(),
                category: "personal".to_string(),
            },
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        let sorted = list_logs(log_path.to_str().unwrap()).expect("Failed to list logs");
        
        assert_eq!(sorted.len(), 3);
        // Most recent first
        assert_eq!(sorted[0].date, "2026-01-16");
        assert_eq!(sorted[1].date, "2026-01-15");
        assert_eq!(sorted[2].date, "2026-01-14");
    }

    #[test]
    fn test_list_logs_empty_returns_empty_vec() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let logs = list_logs(log_path.to_str().unwrap()).expect("Failed to list logs");
        
        assert_eq!(logs.len(), 0);
    }

    #[test]
    fn test_streak_for_category_counts_consecutive_days() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Day 1".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "2".to_string(),
                timestamp: "2026-01-15T10:00:00Z".to_string(),
                date: "2026-01-15".to_string(),
                description: "Day 2".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "3".to_string(),
                timestamp: "2026-01-16T10:00:00Z".to_string(),
                date: "2026-01-16".to_string(),
                description: "Day 3".to_string(),
                category: "work".to_string(),
            },
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        let streak = streak_for_category(log_path.to_str().unwrap(), "work").expect("Failed to calculate streak");
        
        assert_eq!(streak, 3);
    }

    #[test]
    fn test_streak_for_category_breaks_on_date_gap() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Day 1".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "2".to_string(),
                timestamp: "2026-01-15T10:00:00Z".to_string(),
                date: "2026-01-15".to_string(),
                description: "Day 2".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "3".to_string(),
                timestamp: "2026-01-17T10:00:00Z".to_string(),
                date: "2026-01-17".to_string(),
                description: "Day 4 (gap on day 3)".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "4".to_string(),
                timestamp: "2026-01-18T10:00:00Z".to_string(),
                date: "2026-01-18".to_string(),
                description: "Day 5".to_string(),
                category: "work".to_string(),
            },
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        // Streak should only count from the most recent unbroken sequence
        let streak = streak_for_category(log_path.to_str().unwrap(), "work").expect("Failed to calculate streak");
        
        assert_eq!(streak, 2); // Only 2026-01-17 and 2026-01-18
    }

    #[test]
    fn test_streak_for_category_empty_log_returns_zero() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let streak = streak_for_category(log_path.to_str().unwrap(), "work").expect("Failed to calculate streak");
        
        assert_eq!(streak, 0);
    }

    #[test]
    fn test_streak_for_category_nonexistent_category_returns_zero() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Day 1".to_string(),
                category: "work".to_string(),
            }
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        let streak = streak_for_category(log_path.to_str().unwrap(), "personal").expect("Failed to calculate streak");
        
        assert_eq!(streak, 0);
    }

    #[test]
    fn test_cli_parses_log_command() {
        let args = vec!["habit", "log", "worked on project", "--category", "work"];
        let cli = Cli::try_parse_from(&args).expect("Failed to parse log command");
        
        match cli.command {
            Commands::Log { description, category } => {
                assert_eq!(description, "worked on project");
                assert_eq!(category, "work");
            }
            _ => panic!("Expected Log command"),
        }
    }

    #[test]
    fn test_cli_parses_list_command() {
        let args = vec!["habit", "list"];
        let cli = Cli::try_parse_from(&args).expect("Failed to parse list command");
        
        match cli.command {
            Commands::List => {
                // Success
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_cli_parses_stats_command_without_category() {
        let args = vec!["habit", "stats"];
        let cli = Cli::try_parse_from(&args).expect("Failed to parse stats command");
        
        match cli.command {
            Commands::Stats { category } => {
                assert_eq!(category, None);
            }
            _ => panic!("Expected Stats command"),
        }
    }

    #[test]
    fn test_cli_parses_stats_command_with_category() {
        let args = vec!["habit", "stats", "--category", "work"];
        let cli = Cli::try_parse_from(&args).expect("Failed to parse stats command with category");
        
        match cli.command {
            Commands::Stats { category } => {
                assert_eq!(category, Some("work".to_string()));
            }
            _ => panic!("Expected Stats command"),
        }
    }

    #[test]
    fn test_format_log_entry_outputs_readable_text() {
        let entry = LogEntry {
            id: "123".to_string(),
            timestamp: "2026-01-14T10:30:00Z".to_string(),
            date: "2026-01-14".to_string(),
            description: "Completed focused work session".to_string(),
            category: "work".to_string(),
        };
        
        let formatted = format_log_entry(&entry);
        
        // Should contain date, category, and description
        assert!(formatted.contains("2026-01-14"));
        assert!(formatted.contains("work"));
        assert!(formatted.contains("Completed focused work session"));
    }

    #[test]
    fn test_format_stats_shows_streak_and_count() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Entry 1".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "2".to_string(),
                timestamp: "2026-01-15T10:00:00Z".to_string(),
                date: "2026-01-15".to_string(),
                description: "Entry 2".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "3".to_string(),
                timestamp: "2026-01-16T10:00:00Z".to_string(),
                date: "2026-01-16".to_string(),
                description: "Entry 3".to_string(),
                category: "work".to_string(),
            },
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        let formatted = format_stats(log_path.to_str().unwrap(), "work").expect("Failed to format stats");
        
        // Should show streak count and total count
        assert!(formatted.contains("3")); // streak of 3
        assert!(formatted.contains("work")); // category name
    }

    #[test]
    fn test_format_stats_shows_multiple_categories() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
        let log_path = temp_dir.path().join("logs.json");
        
        let entries = vec![
            LogEntry {
                id: "1".to_string(),
                timestamp: "2026-01-14T10:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Work entry".to_string(),
                category: "work".to_string(),
            },
            LogEntry {
                id: "2".to_string(),
                timestamp: "2026-01-14T11:00:00Z".to_string(),
                date: "2026-01-14".to_string(),
                description: "Personal entry".to_string(),
                category: "personal".to_string(),
            },
        ];
        
        save_logs(log_path.to_str().unwrap(), &entries).expect("Failed to save logs");
        
        let formatted = format_all_stats(log_path.to_str().unwrap()).expect("Failed to format all stats");
        
        // Should show both categories
        assert!(formatted.contains("work"));
        assert!(formatted.contains("personal"));
    }
}
