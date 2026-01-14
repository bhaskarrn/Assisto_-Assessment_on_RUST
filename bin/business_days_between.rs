use chrono::{NaiveDate, Datelike, Duration, Weekday};
use std::io;

fn business_days_between(start: NaiveDate, end: NaiveDate) -> i32 {
    let mut count = 0;
    let mut current = start;

    while current <= end {
        let day = current.weekday();
        if day != Weekday::Sat && day != Weekday::Sun {
            count += 1;
        }
        current += Duration::days(1);
    }

    count
}

fn main() {
    let mut input = String::new();

    println!("Enter start date (YYYY-MM-DD):");
    io::stdin().read_line(&mut input).unwrap();
    let start = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    input.clear();
    println!("Enter end date (YYYY-MM-DD):");
    io::stdin().read_line(&mut input).unwrap();
    let end = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = business_days_between(start, end);
    println!("{}", result);
}
