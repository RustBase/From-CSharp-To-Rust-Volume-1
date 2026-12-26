// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.9.2
fn main() {
    let event_name = "Rust Meetup";
    let badge_number: u16 = 42;
    let seat = 'B';
    let checked_in = true;
    let middle_name: Option<&str> = None;

    // to_string comes with Display: numbers, char and bool have it
    let number_text = badge_number.to_string();
    let seat_text = seat.to_string();
    let flag_text = checked_in.to_string();
    println!("number: {number_text}, seat: {seat_text}");
    println!("checked in: {flag_text}");

    // format! fills the holes and returns a new String
    let label = format!("{event_name} #{badge_number}, seat {seat}");
    println!("label: {label}");

    // an Option has no to_string: choose the text for None first
    let middle_text = middle_name.unwrap_or("none").to_string();
    println!("middle name: {middle_text}");

    // Takeaway: 42, B and true, lower case
    assert_eq!((number_text.as_str(), seat_text.as_str()), ("42", "B"));
    assert_eq!(flag_text, "true");
    assert_eq!(false.to_string(), "false");
    // Takeaway: format! calls the same Display code as to_string
    assert_eq!(label, "Rust Meetup #42, seat B");
    assert_eq!(format!("{badge_number}"), number_text);
    // Watch out: "True" does not parse as a bool
    assert!("True".parse::<bool>().is_err());
    // Watch out: a float gives the shortest text that reads back the same
    assert_eq!(21.5_f64.to_string(), "21.5");
    assert_eq!(1.0_f64.to_string(), "1");
    assert_eq!((0.1_f64 + 0.2).to_string(), "0.30000000000000004");
    // Watch out: to_string on a &str copies the text into a new String
    let event_text = event_name.to_string();
    assert_eq!(event_text, event_name);
    assert!(!std::ptr::eq(event_text.as_str(), event_name));
}
