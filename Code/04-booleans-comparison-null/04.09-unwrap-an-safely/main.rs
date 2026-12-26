// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.9.2
fn main() {
    let attempts: Option<u8> = Some(2);
    let no_attempts: Option<u8> = None;

    // match handles both cases
    match attempts {
        Some(count) => println!("PX-4821: {count} attempts"),
        None => println!("PX-4821: no attempts yet"),
    }
    // match is an expression, so it can give a value
    let label = match no_attempts {
        Some(_) => "some attempts",
        None => "no attempts yet",
    };
    println!("new parcel: {label}");

    // unwrap_or gives a default for None, like ??
    let count_or_zero = attempts.unwrap_or(0);
    let no_count = no_attempts.unwrap_or(0);
    println!("counts: {count_or_zero} and {no_count}");

    // Takeaway: the defaults
    assert_eq!((count_or_zero, no_count), (2, 0));
    // Watch out: unwrap() takes the value out, and would panic on None
    assert!(no_attempts.is_none());
    assert_eq!(attempts.unwrap(), 2);

    lazy_default();
}

// Code 4.9.4
fn depot_count() -> u8 {
    println!("asking the depot for the count");
    0
}

fn lazy_default() {
    let recorded_attempts: Option<u8> = Some(2);
    let missing_attempts: Option<u8> = None;

    // unwrap_or_else calls depot_count only when the value is missing
    let new_count = missing_attempts.unwrap_or_else(depot_count);
    let known_count = recorded_attempts.unwrap_or_else(depot_count);
    println!("new parcel: {new_count}, PX-4821: {known_count}");

    // Takeaway: depot_count ran once, for the None
    assert_eq!((new_count, known_count), (0, 2));
}
