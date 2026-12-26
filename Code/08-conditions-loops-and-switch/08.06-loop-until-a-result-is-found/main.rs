// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.6.2
fn main() {
    let mut hour: i8 = 0;
    let first_warm_hour = loop {
        let forecast = 12 + 3 * hour;
        if forecast > 20 {
            println!("    hour {hour}: {forecast} is above 20, stopping");
            break hour;
        }
        hour += 1;
    };
    println!("first hour above 20 degrees: {first_warm_hour}");
    // Check: run the other sections
    with_tuple();
    with_option();
}

// Code 8.6.4
fn with_tuple() {
    let mut hour: i8 = 0;
    let (warm_hour, warm_forecast) = loop {
        let forecast = 12 + 3 * hour;
        if forecast > 20 {
            println!("    hour {hour}: {forecast} is above 20, stopping");
            break (hour, forecast);
        }
        hour += 1;
    };
    println!("warm at hour {warm_hour}: {warm_forecast} degrees");
}

// Code 8.6.6
fn with_option() {
    let mut hour: i8 = 0;
    let first_hot_hour = loop {
        if hour == 24 {
            println!("    hour {hour}: the day is over, stopping");
            break None;
        }
        if 12 + 3 * hour > 90 {
            println!("    hour {hour}: above 90, stopping");
            break Some(hour);
        }
        hour += 1;
    };
    match first_hot_hour {
        Some(found) => println!("first hour above 90 degrees: {found}"),
        None => println!("first hour above 90 degrees: none today"),
    }

    // Takeaway: the same search with a lower threshold finds hour 3
    let mut hour: i8 = 0;
    let found = loop {
        if hour == 24 {
            break None;
        }
        if 12 + 3 * hour > 20 {
            break Some(hour);
        }
        hour += 1;
    };
    assert_eq!(found, Some(3));
}
