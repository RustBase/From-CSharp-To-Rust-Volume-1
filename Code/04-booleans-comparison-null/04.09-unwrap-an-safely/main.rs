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
fn next_slot() -> u8 {
    println!("looking up the next slot");
    1
}

fn lazy_default() {
    let recorded: Option<u8> = Some(2);
    let fresh: Option<u8> = None;

    // unwrap_or_else calls next_slot only when the value is missing
    let first_attempt = fresh.unwrap_or_else(next_slot);
    let known = recorded.unwrap_or_else(next_slot);
    println!("first attempt: {first_attempt}, known: {known}");

    // Takeaway: next_slot ran once, for the None
    assert_eq!((first_attempt, known), (1, 2));
}
