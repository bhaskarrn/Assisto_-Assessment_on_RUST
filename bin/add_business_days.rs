use chrono::{NaiveDate, Datelike, Duration, Weekday};
use std::io;

fn add_business_days(start: NaiveDate, days: i32) -> NaiveDate {
    let mut current = start;
    let mut added = 0;

    while added < days {
        current += Duration::days(1);
        let day = current.weekday();

        if day != Weekday::Sat && day != Weekday::Sun {
            added += 1;
        }
    }

    current
}

fn main() {
    let mut input = String::new();

    println!("Enter start date (YYYY-MM-DD):");
    io::stdin().read_line(&mut input).unwrap();
    let start = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    input.clear();
    println!("Enter number of business days to add:");
    io::stdin().read_line(&mut input).unwrap();
    let days: i32 = input.trim().parse().unwrap();

    let result = add_business_days(start, days);
    println!("{}", result);
}
