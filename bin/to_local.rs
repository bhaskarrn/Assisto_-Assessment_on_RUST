use chrono::{NaiveDate, NaiveDateTime, Utc, Local, TimeZone};
use std::io;

fn to_local(date: NaiveDate) -> String {
    let utc_midnight = NaiveDateTime::new(
        date,
        chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
    );

    let utc_datetime = Utc.from_utc_datetime(&utc_midnight);
    let local_datetime = utc_datetime.with_timezone(&Local);

    local_datetime.to_string()
}

fn main() {
    println!("Enter a UTC date (YYYY-MM-DD):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    let result = to_local(date);
    println!("{}", result);
}
