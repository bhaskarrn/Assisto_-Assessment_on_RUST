use chrono::{Local, NaiveDate};
use std::io;

fn is_yesterday(date: NaiveDate) -> bool {
    let today = Local::now().date_naive();
    let yesterday = today.pred_opt().unwrap();
    date == yesterday
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = is_yesterday(date);
    println!("{}", result);
}
