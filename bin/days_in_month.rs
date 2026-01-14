use chrono::{NaiveDate, Datelike};
use std::io;

fn days_in_month(year: i32, month: u32) -> u32 {
    let first_day_next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };

    let last_day_this_month = first_day_next_month.pred_opt().unwrap();
    last_day_this_month.day()
}

fn main() {
    let mut input = String::new();

    println!("Enter year:");
    io::stdin().read_line(&mut input).unwrap();
    let year: i32 = input.trim().parse().unwrap();

    input.clear();

    println!("Enter month (1-12):");
    io::stdin().read_line(&mut input).unwrap();
    let month: u32 = input.trim().parse().unwrap();

    let result = days_in_month(year, month);
    println!("{}", result);
}
