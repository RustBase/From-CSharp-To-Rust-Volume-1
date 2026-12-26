// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.11.2
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    let readings: [i8; 3] = [12, 15, 9];
    let mut warmest: usize = 0;

    // enumerate() pairs each item with its position, from 0
    for (i, t) in readings.iter().enumerate() {
        println!("    {i}: {} {t}", days[i]);
        if *t > readings[warmest] {
            warmest = i;
        }
    }
    println!("warmest: {}", days[warmest]);
    // a neighbor needs the index itself
    for i in 1..readings.len() {
        if readings[i] > readings[i - 1] {
            println!("    {i}: rose on {}", days[i]);
        }
    }

    // Watch out: enumerate after rev counts from 0 again
    let mut first: (usize, &str) = (9, "");
    for (i, day) in days.iter().rev().enumerate() {
        first = (i, *day);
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
    for (i, (day, w)) in weekdays.iter().zip(&wind).enumerate() {
        println!("    {i}: {day} wind: {w} km/h");
    }
    // a third sequence is a second zip, so the pattern nests
    let week = weekdays.iter().zip(&noon).zip(&wind);
    for (i, ((day, t), w)) in week.enumerate() {
        if *w > 20 {
            println!("    {i}: {day} windy at {t} degrees");
        }
    }
}
