use chrono::{Local, NaiveDate};
use std::io;

fn is_tomorrow(date: NaiveDate) -> bool {
    let today = Local::now().date_naive();
    let tomorrow = today.succ_opt().unwrap();
    date == tomorrow
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = is_tomorrow(date);
    println!("{}", result);
}
