// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.7.2
static STATION: &str = "Hilltop";
static MAX_READINGS: u8 = 24;

fn show_limit() {
    println!("{STATION}: up to {MAX_READINGS} readings a day");
}

fn record_reading(readings: &mut u8) {
    *readings += 1;
}

fn main() {
    show_limit();
    let mut readings = 4;
    record_reading(&mut readings);
    record_reading(&mut readings);
    println!("{STATION}: {readings} readings taken");

    // Takeaway 2: the caller's variable went from 4 to 6
    assert_eq!(readings, 6);

    initialize_once();
}

// Code 2.7.4
fn initialize_once() {
    use std::sync::{LazyLock, OnceLock};

    static STATION: &str = "Hilltop";
    static GREETING: LazyLock<String> = LazyLock::new(build_greeting);

    fn build_greeting() -> String {
        println!("building the greeting");
        format!("Good morning from {STATION}")
    }

    let first = GREETING.as_str();
    println!("first: {first}");
    let second = GREETING.as_str();
    println!("second: {second}");

    // Takeaway 4: both reads see the one String
    assert!(std::ptr::eq(first, second));

    // Watch out: OnceLock is empty until set, and a second set is refused
    static OBSERVER: OnceLock<String> = OnceLock::new();
    assert_eq!(OBSERVER.get(), None);
    assert_eq!(OBSERVER.set(String::from("Mary")), Ok(()));
    let refused = OBSERVER.set(String::from("John Smith"));
    assert_eq!(refused, Err(String::from("John Smith")));
    assert_eq!(OBSERVER.get().map(String::as_str), Some("Mary"));
}
