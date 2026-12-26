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
    /// Start Date in YYYY/MM format (also accepts YYYY-MM)
    #[arg(short, long)]
    start_date: String,

    /// Base folder path relative to your Obsidian vault root (YYYY/MMM is appended automatically)
    #[arg(short, long)]
    output_path: String,
}

fn main() {
    env_logger::init();
    let args = ScriptArgs::parse();

    // 1. Parse the input (expects YYYY/MM or YYYY-MM)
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

    // Build vault-relative folder path: <output_path>/YYYY/MMM (e.g., Work/2027/Jan)
    let base_path = args.output_path.trim_matches('/');
    let month_folder = start_of_month.format("%Y/%b");
    let full_folder = if base_path.is_empty() {
        month_folder.to_string()
    } else {
        format!("{}/{}", base_path, month_folder)
    };
    let vault_path = format!("path={}", full_folder);

    info!("Generating notes for {:04}-{:02} in {}", year, month, full_folder);

    // 2. Iterate through every day of the month
    let mut current_day = start_of_month;
    while current_day.month() == month {
        let date_name = format!("name={:04}-{:02}-{:02}.md", year, month, current_day.day());

        debug!(
            "Executing obsidian create with {} {} template=Work day",
            date_name, vault_path
        );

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
        match current_day.succ_opt() {
            Some(next) => current_day = next,
            None => break,
        }
    }

    info!("Done!");
}