use chrono::{Local, NaiveDate};
use std::io;

fn is_today(date: NaiveDate) -> bool {
    let today = Local::now().date_naive();
    date == today
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = is_today(date);
    println!("{}", result);
}
