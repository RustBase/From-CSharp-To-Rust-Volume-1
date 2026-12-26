// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.11.2
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    let readings: [i8; 3] = [12, 15, 9];
    let mut warmest: usize = 0;

    // enumerate() pairs each item with its position, from 0
    for (j, reading) in readings.iter().enumerate() {
        println!("    day {j}: {}, {reading} degrees", days[j]);
        if *reading > readings[warmest] {
            warmest = j;
        }
    }
    println!("warmest: {}", days[warmest]);
    // a neighbor needs the index itself
    for j in 1..readings.len() {
        if readings[j] > readings[j - 1] {
            println!("    day {j}: rose on {}", days[j]);
        }
    }

    // Watch out: enumerate after rev counts from 0 again
    let mut first: (usize, &str) = (9, "");
    for (j, day) in days.iter().rev().enumerate() {
        first = (j, *day);
        break;
    }
    assert_eq!(first, (0, "Wed"));

    together();
}

// Code 8.11.4
fn together() {
    let weekdays = ["Mon", "Tue", "Wed"];
    let noon: [i8; 3] = [12, 15, 9];
    let wind: [u8; 2] = [5, 30];

    // zip pairs items at the same position; it stops at the shorter
    // enumerate() after zip numbers the pairs
    for (j, (day, speed)) in weekdays.iter().zip(&wind).enumerate() {
        println!("    day {j}: {day}, wind {speed} km/h");
    }
    // a third sequence is a second zip, so the pattern nests
    let week = weekdays.iter().zip(&noon).zip(&wind);
    for (j, ((day, reading), speed)) in week.enumerate() {
        if *speed > 20 {
            println!("    day {j}: {day}, windy at {reading} degrees");
        }
    }
}
