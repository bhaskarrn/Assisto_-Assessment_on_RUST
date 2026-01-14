use chrono::{NaiveDateTime, TimeZone};
use chrono_tz::Tz;
use std::io;
use std::str::FromStr;

fn main() {
    println!("Enter date & time (YYYY-MM-DD HH:MM):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let datetime = match NaiveDateTime::parse_from_str(input.trim(), "%Y-%m-%d %H:%M") {
        Ok(dt) => dt,
        Err(_) => {
            println!("❌ Invalid date or time. Example: 2026-01-10 07:30");
            return;
        }
    };

    input.clear();
    println!("Enter FROM timezone (e.g. EST, PST, UTC):");
    io::stdin().read_line(&mut input).unwrap();

    let from_tz = match Tz::from_str(input.trim()) {
        Ok(tz) => tz,
        Err(_) => {
            println!("❌ Invalid FROM timezone");
            return;
        }
    };

    input.clear();
    println!("Enter TO timezone (e.g. PST, UTC, IST):");
    io::stdin().read_line(&mut input).unwrap();

    let to_tz = match Tz::from_str(input.trim()) {
        Ok(tz) => tz,
        Err(_) => {
            println!("❌ Invalid TO timezone");
            return;
        }
    };

    let from_time = from_tz.from_local_datetime(&datetime).unwrap();
    let to_time = from_time.with_timezone(&to_tz);

    println!("{}", to_time.format("%Y-%m-%d %H:%M %Z"));
}
