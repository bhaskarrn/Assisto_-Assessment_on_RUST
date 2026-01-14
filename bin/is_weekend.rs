use chrono::{NaiveDate, Weekday, Datelike};
use std::io;

fn is_weekend(date: NaiveDate) -> bool {
    let day = date.weekday();
    day == Weekday::Sat || day == Weekday::Sun
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = is_weekend(date);
    println!("{}", result);
}
