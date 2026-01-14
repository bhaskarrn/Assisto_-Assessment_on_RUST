use chrono::{NaiveDate, NaiveDateTime, Local, TimeZone, Utc};
use std::io;

fn to_utc(date: NaiveDate) -> String {
    let local_midnight = NaiveDateTime::new(
        date,
        chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
    );

    let local_datetime = Local.from_local_datetime(&local_midnight).unwrap();
    let utc_datetime = local_datetime.with_timezone(&Utc);

    utc_datetime.to_string()
}

fn main() {
    println!("Enter a local date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = to_utc(date);
    println!("{}", result);
}
