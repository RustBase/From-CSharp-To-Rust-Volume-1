// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.1.2
fn main() {
    let attendee = "Mary";
    let city = "東京";
    // \" is a quote, in both languages
    let welcome = "Welcome to \"Rust Meetup\", Mary!";
    println!("welcome: {welcome}");
    // raw: backslashes as typed
    let badge_path = r"C:\badges\meetup\mary.png";
    let escaped_path = "C:\\badges\\meetup\\mary.png";
    println!("typed path: {badge_path}");
    println!("escaped path: {escaped_path}");
    // format! builds a new String
    let badge_number: u16 = 42;
    let badge_line = format!("{attendee} from {city}, badge {badge_number}");
    println!("badge: {badge_line}");

    // Takeaway: the two paths are the same text
    assert_eq!(badge_path, escaped_path);
    // Takeaway: a literal is a &'static str, format! gives a String
    let _: &'static str = attendee;
    let _: String = badge_line;
}
