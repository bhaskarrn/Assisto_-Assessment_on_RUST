use chrono::{NaiveDate, Local, Datelike};
use std::io;

fn calculate_age(birth_date: NaiveDate, reference_date: NaiveDate) -> i32 {
    let mut age = reference_date.year() - birth_date.year();

    if (reference_date.month(), reference_date.day())
        < (birth_date.month(), birth_date.day())
    {
        age -= 1;
    }

    age
}

fn main() {
    let mut input = String::new();

    println!("Enter birth date (YYYY-MM-DD):");
    io::stdin().read_line(&mut input).unwrap();
    let birth_date = NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap();

    input.clear();
    println!("Enter reference date (YYYY-MM-DD) or press ENTER to use today:");
    io::stdin().read_line(&mut input).unwrap();

    let reference_date = if input.trim().is_empty() {
        Local::now().date_naive()
    } else {
        NaiveDate::parse_from_str(input.trim(), "%Y-%m-%d").unwrap()
    };

    let age = calculate_age(birth_date, reference_date);
    println!("{}", age);
}
