use chrono::{NaiveDateTime, Utc};
use std::io;

fn from_unix_timestamp(timestamp: i64) -> String {
    let datetime = NaiveDateTime::from_timestamp_opt(timestamp, 0).unwrap();
    let date = datetime.date();
    date.to_string()
}

fn main() {
    println!("Enter Unix timestamp (seconds):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let timestamp: i64 = input.trim().parse().unwrap();

    let result = from_unix_timestamp(timestamp);
    println!("{}", result);
}
