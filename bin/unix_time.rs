use chrono::{NaiveDate, NaiveDateTime, Utc};
use std::io;

fn to_unix_timestamp(date: NaiveDate) -> i64 {
    let datetime = NaiveDateTime::new(date, chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap());
    datetime.and_utc().timestamp()
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = to_unix_timestamp(date);
    println!("{}", result);
}
