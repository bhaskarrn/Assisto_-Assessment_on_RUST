use chrono::{NaiveDate, Datelike, Duration, Weekday};
use std::io;

fn previous_business_day(date: NaiveDate) -> NaiveDate {
    let mut prev = date - Duration::days(1);

    while prev.weekday() == Weekday::Sat || prev.weekday() == Weekday::Sun {
        prev -= Duration::days(1);
    }

    prev
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = previous_business_day(date);
    println!("{}", result);
}
