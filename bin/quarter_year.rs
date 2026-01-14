use chrono::{NaiveDate, Datelike};
use std::io;

fn quarter(date: NaiveDate) -> u32 {
    let month = date.month();
    ((month - 1) / 3) + 1
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = quarter(date);
    println!("{}", result);
}
