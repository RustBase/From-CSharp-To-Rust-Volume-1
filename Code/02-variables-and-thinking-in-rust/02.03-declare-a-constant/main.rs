// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.3.2
const MAX_READINGS: u16 = 24;
const MINUTES_PER_READING: u16 = 24 * 60 / MAX_READINGS;
static STATION: &str = "Hilltop";

fn main() {
    println!("{STATION}: up to {MAX_READINGS} readings a day");
    println!("one reading every {MINUTES_PER_READING} minutes");

    // Takeaway 2: the compiler worked out 60 from another const
    assert_eq!(MINUTES_PER_READING, 60);
    // Takeaway 4: every use of a static is the same place in memory
    assert!(std::ptr::eq(&STATION, &STATION));

    const_fn_section();
}

// Code 2.3.4
fn const_fn_section() {
    const MAX_READINGS: u16 = 24;
    const MINUTES_PER_READING: u16 = minutes_between(MAX_READINGS);

    const fn minutes_between(readings: u16) -> u16 {
        24 * 60 / readings
    }

    println!("every {MINUTES_PER_READING} minutes");
    let busy_day = minutes_between(30);
    println!("at 30 a day: every {busy_day} minutes");

    // Takeaway 5: a const block asks for compile-time evaluation
    assert_eq!(const { minutes_between(30) }, 48);
    // Watch out: dividing by zero has no value; at compile time it is E0080
    assert_eq!((24u16 * 60).checked_div(0), None);
}
