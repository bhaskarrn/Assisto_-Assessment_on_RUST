use chrono::{NaiveDate, Local};
use std::io;

fn format_relative(date: NaiveDate, base_date: NaiveDate) -> String {
    let diff = date.signed_duration_since(base_date).num_days();

    match diff {
        -1 => "yesterday".to_string(),
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        d if d > 1 => format!("in {} days", d),
        d => format!("{} days ago", -d),
    }
}

fn main() {
    println!("Enter a date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let base_date = Local::now().date_naive();

    let result = format_relative(date, base_date);
    println!("{}", result);
}
