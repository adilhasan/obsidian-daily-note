use clap::Parser;
use log::{self, debug};
use std::{collections::HashMap, path::PathBuf, process::Command, str::FromStr};

#[derive(Parser, Debug)]
struct ScriptArgs {
    //Start Date
    start_date: String,
    //Output Path
    output_path: String,
}

fn main() {
    // TODO: What I want to do is to be able to read in the date (year and month) and the directory where to put the
    // markdown files. The program should execute the obsidian command to create the files in the right location.
    // I will need clap, log and some system to allow me to run system commands. I will need to loop over the start date and generate
    // all the dates to the end of the month.
    env_logger::init();
    let args = ScriptArgs::parse();
    log::debug!("args: {:?}", &args);
    let cpts = &args.start_date.split("/").collect::<Vec<&str>>();
    log::debug!("date cpts: {:?}", &cpts);
    let year = i32::from_str(cpts[0]).unwrap();
    let month = i32::from_str(cpts[1]).unwrap();
    log::debug!("year {:?} month {:?}", year, month);
    log::debug!("month {}", time::Month::April.length(2026));

    let month_days: HashMap<i32, u8> = HashMap::from([
        (1, time::Month::January.length(year)),
        (2, time::Month::February.length(year)),
        (3, time::Month::March.length(year)),
        (4, time::Month::April.length(year)),
        (5, time::Month::May.length(year)),
        (6, time::Month::June.length(year)),
        (7, time::Month::July.length(year)),
        (8, time::Month::August.length(year)),
        (9, time::Month::September.length(year)),
        (10, time::Month::October.length(year)),
        (11, time::Month::November.length(year)),
        (12, time::Month::December.length(year)),
    ]);
    let out_path = "path=".to_string() + &args.output_path;
    for day in 1..month_days[&month] + 1 {
        let mut ymd_date = String::new();
        if month < 10 {
            if day < 10 {
                ymd_date = "name=".to_string()
                    + &year.to_string()
                    + "-0"
                    + &month.to_string()
                    + "-0"
                    + &day.to_string();
            } else {
                ymd_date = "name=".to_string()
                    + &year.to_string()
                    + "-0"
                    + &month.to_string()
                    + "-"
                    + &day.to_string();
            }
        } else {
            if day < 10 {
                ymd_date = "name=".to_string()
                    + &year.to_string()
                    + "-0"
                    + &month.to_string()
                    + "-0"
                    + &day.to_string();
            } else {
                ymd_date = "name=".to_string()
                    + &year.to_string()
                    + "-0"
                    + &month.to_string()
                    + "-"
                    + &day.to_string();
            }
        }
        log::debug!("ymd date is {}", ymd_date);
        let output = Command::new("obsidian")
            .arg("create")
            .arg(ymd_date)
            .arg(&out_path)
            .arg("template=Work day")
            .status()
            .expect("obsidian should run");
        log::debug!("output is {:?}", output);
    }
}
