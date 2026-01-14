use chrono::{NaiveDate, Datelike, Duration, Weekday};
use std::io;

fn next_business_day(date: NaiveDate) -> NaiveDate {
    let mut next = date + Duration::days(1);

    while next.weekday() == Weekday::Sat || next.weekday() == Weekday::Sun {
        next += Duration::days(1);
    }

    next
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = next_business_day(date);
    println!("{}", result);
}
