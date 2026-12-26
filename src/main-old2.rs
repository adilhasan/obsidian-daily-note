use chrono::{Datelike, NaiveDate};
use clap::Parser;
use log::{debug, error, info};
use std::process::Command;

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Generates daily Obsidian notes for a specific month"
)]
struct ScriptArgs {
    /// Start Date in YYYY/MM format
    #[arg(short, long)]
    start_date: String,

    /// Output Path inside your Obsidian vault
    #[arg(short, long)]
    output_path: String,
}

fn main() {
    env_logger::init();
    let args = ScriptArgs::parse();

    // 1. Parse the input (Expects YYYY/MM)
    // We append "/01" to make it a valid NaiveDate for parsing
    let date_str = format!("{}/01", args.start_date.replace('-', "/"));
    let start_of_month = match NaiveDate::parse_from_str(&date_str, "%Y/%m/%d") {
        Ok(date) => date,
        Err(e) => {
            error!("Invalid date format. Please use YYYY/MM. Error: {}", e);
            return;
        }
    };

    let year = start_of_month.year();
    let month = start_of_month.month();

    info!("Generating notes for {:04}-{:02}", year, month);

    // 2. Iterate through days of the month
    // Chrono makes it easy to find the next month and loop until we hit it
    let mut current_day = start_of_month;
    while current_day.month() == month {
        // format! with :02 handles the leading zeros automatically
        let date_name = format!("name={:04}-{:02}-{:02}.md", year, month, current_day.day());
        let vault_path = format!("path=/{}", args.output_path);

        debug!("Executing obsidian create for: {}", current_day);

        let status = Command::new("obsidian")
            .arg("create")
            .arg(&date_name)
            .arg(&vault_path)
            .arg("template=Work day")
            .status();

        match status {
            Ok(s) if s.success() => debug!("Successfully created note for {}", current_day.day()),
            Ok(s) => error!(
                "Obsidian failed with status: {} for day {}",
                s,
                current_day.day()
            ),
            Err(e) => error!("Failed to execute obsidian command: {}", e),
        }

        // Move to the next day
        current_day = current_day.succ_opt().unwrap_or(current_day);
        if current_day == start_of_month {
            break;
        } // Safety break
    }

    info!("Done!");
}
