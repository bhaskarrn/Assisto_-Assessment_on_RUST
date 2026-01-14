use chrono::{NaiveDate, Datelike};
use std::io;

fn week_number(date: NaiveDate) -> u32 {
    date.iso_week().week()
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = week_number(date);
    println!("{}", result);
}