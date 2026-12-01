use chrono::{Datelike, Duration, Local, NaiveDate};

use std::env;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};

fn notes_dir() -> Result<String, Box<dyn Error>> {
    if let Ok(dir) = env::var("NOTES_DIR") {
        return Ok(dir);
    }
    let home = env::var("HOME")?;
    Ok(format!("{home}/notes"))
}

fn weekly_file_path() -> Result<String, Box<dyn Error>> {
    let dir = notes_dir()?;
    Ok(format!("{dir}/weekly.txt"))
}

fn print_weekly_board() -> Result<(), Box<dyn Error>> {
    let path = weekly_file_path()?;
    match fs::read_to_string(&path) {
        Ok(contents) => {
            let trimmed = contents.trim();
            if trimmed.is_empty() {
                println!("Weekly board is empty. Run `kelan weekly` to set your goals.");
            } else {
                println!("--- Weekly Vision Board ---");
                println!("{trimmed}");
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            println!("No weekly board yet. Run `kelan weekly` to create one.");
        }
        Err(err) => return Err(err.into()),
    }
    Ok(())
}

fn print_welcome() -> Result<(), Box<dyn Error>> {
    println!("╷╭ ╭─╴╷  ╭─╮╭╮╷");
    println!("├┴╮├╴ │  ├─┤│╰┤");
    println!("╵ ╵╰─╴╰─╴╵ ╵╵ ╵");
    println!();
    print_weekly_board()?;

    Ok(())
}

fn today_file_path() -> Result<String, Box<dyn Error>> {
    let dir = notes_dir()?;
    let date = Local::now().format("%Y-%m-%d").to_string();
    Ok(format!("{dir}/{date}.txt"))
}

fn print_note_names() -> Result<(), Box<dyn Error>> {
    let dir = notes_dir()?;

    if fs::metadata(&dir).is_err() {
        println!("Notes directory does not exist yet: {dir}.");
        return Ok(());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if !entry.path().is_file() {
            continue;
        }
        if let Some(name) = entry.file_name().to_str() {
            entries.push(name.to_string());
        }
    }

    entries.sort();

    if entries.is_empty() {
        println!("No notes found in {dir}.");
        return Ok(());
    }

    println!("--- Notes ---");
    for name in entries {
        println!("{name}");
    }

    Ok(())
}

fn print_month_calendar() -> Result<(), Box<dyn Error>> {
    let now = Local::now();
    let year = now.year();
    let month = now.month();

    let first_day = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or("Invalid calendar date.")?;
    let offset = first_day.weekday().num_days_from_sunday();

    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let next_month_first = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .ok_or("Invalid next month date.")?;
    let days_in_month = (next_month_first - Duration::days(1)).day();

    println!("{year}-{month:02}");
    println!("Su Mo Tu We Th Fr Sa");

    for _ in 0..offset {
        print!("   ");
    }

    for day in 1..=days_in_month {
        print!("{day:>2} ");
        if (offset + day) % 7 == 0 {
            println!();
        }
    }

    if (offset + days_in_month) % 7 != 0 {
        println!();
    }

    Ok(())
}

fn read_multiline() -> Result<String, Box<dyn Error>> {
    println!("Enter lines (type 'done' on a new line to finish):");
    let stdin = io::stdin();
    let mut lines = Vec::new();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim() == "done" {
            break;
        }
        lines.push(line);
    }

    Ok(lines.join("\n"))
}

pub fn print_help() {
    let banner = r#"
╷╭ ╭─╴╷  ╭─╮╭╮╷
├┴╮├╴ │  ├─┤│╰┤
╵ ╵╰─╴╰─╴╵ ╵╵ ╵
    "#;
    println!("{banner}");
    println!("USAGE:");
    println!("  kelan [command] [arguments]");
    println!();
    println!("COMMANDS:");
    println!("  (none)             Show the welcome screen and weekly vision board.");
    println!("  read [file_name]   Print a note from ~/notes (defaults to today's note).");
    println!("  append [text...]   Append to today's note (interactive multi-line mode if text omitted; 'done' to finish).");
    println!("  weekly [text...]   Set or replace the weekly vision board (interactive multi-line mode if text omitted; 'done' to finish).");
    println!("  list               List note file names in ~/notes.");
    println!("  stats              Show the first entry, total entries, and current month calendar.");
    println!("  help               Show this help message.");
    println!();
    println!("ENVIRONMENT:");
    println!("  NOTES_DIR          Override default notes directory (~/notes).");
    println!();
    println!("EXAMPLES:");
    println!("  kelan");
    println!("  kelan read");
    println!("  kelan append \"Finished math problem set.\"");
    println!("  kelan weekly \"Focus on exam prep.\"");
    println!("  kelan list");
    println!("  kelan stats");
    println!("  kelan help");
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    match config.command.as_str() {
        "read" => {
            let path = if config.file_path.is_empty() {
                today_file_path()?
            } else {
                let dir = notes_dir()?;
                format!("{dir}/{}", config.file_path)
            };
            let contents = fs::read_to_string(path)?;
            println!("{contents}");
        }
        "append" => {
            let dir = notes_dir()?;
            fs::create_dir_all(&dir)?;
            let path = today_file_path()?;
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;

            let text = match config.text {
                Some(t) => t,
                None => read_multiline()?,
            };

            file.write_all(text.as_bytes())?;
            if !text.ends_with('\n') {
                file.write_all(b"\n")?;
            }
            println!("Appended text successfully.");
        }
        "help" => {
            print_help();
        }
        "weekly" => {
            let dir = notes_dir()?;
            fs::create_dir_all(&dir)?;
            let path = weekly_file_path()?;

            let text = match config.text {
                Some(t) => t,
                None => read_multiline()?,
            };

            let mut content = text;
            if !content.ends_with('\n') {
                content.push('\n');
            }

            fs::write(path, content)?;
            println!("Updated weekly board successfully.");
        }
        "stats" => {
            let dir = notes_dir()?;
            let mut entries = Vec::new();

            if fs::metadata(&dir).is_ok() {
                for entry in fs::read_dir(&dir)? {
                    let entry = entry?;
                    if !entry.path().is_file() {
                        continue;
                    }
                    if let Some(name) = entry.file_name().to_str() {
                        entries.push(name.to_string());
                    }
                }
            }

            entries.sort();
            let number_of_entries = entries.len();
            let first_entry = match entries.first() {
                Some(name) => name.as_str(),
                None => "none",
            };
            println!("First entry: {first_entry}.");
            println!("Number of entries: {number_of_entries}.\n");
            println!("--- Calendar ---");
            print_month_calendar()?;
        }
        "welcome" => {
            print_welcome()?;
        }
        "list" => {
            print_note_names()?;
        }
        _ => {
            return Err("Unknown command: run 'kelan help' to see usage.".into());
        }
    }

    Ok(())
}

pub struct Config {
    pub command: String,
    pub file_path: String,
    pub text: Option<String>,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Ok(Config {
                command: String::from("welcome"),
                file_path: String::new(),
                text: None,
            });
        }

        let command = args[1].clone();

        if command == "help" || command == "-h" || command == "--help" {
            return Ok(Config {
                command: String::from("help"),
                file_path: String::new(),
                text: None,
            });
        }

        match command.as_str() {
            "read" => {
                let file_path = if args.len() >= 3 {
                    args[2].clone()
                } else {
                    String::new()
                };

                Ok(Config {
                    command,
                    file_path,
                    text: None,
                })
            }
            "append" => {
                let text = if args.len() >= 3 {
                    Some(args[2..].join(" "))
                } else {
                    None
                };

                Ok(Config {
                    command,
                    file_path: String::new(),
                    text,
                })
            }
            "weekly" => {
                let text = if args.len() >= 3 {
                    Some(args[2..].join(" "))
                } else {
                    None
                };

                Ok(Config {
                    command,
                    file_path: String::new(),
                    text,
                })
            }
            "stats" => {
                let file_path = if args.len() >= 3 {
                    args[2].clone()
                } else {
                    String::new()
                };

                Ok(Config {
                    command,
                    file_path,
                    text: None,
                })
            }
            "list" => Ok(Config {
                command,
                file_path: String::new(),
                text: None,
            }),
            _ => Err("Unknown command: run 'kelan help' to see usage."),
        }
    }
}
