// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.13.2
fn main() {
    let queued = "ok,low,ok";
    // split hands out the pieces; next() asks for the next one
    let mut parts = queued.split(',');
    let mut low: u8 = 0;
    let mut index: u8 = 0;

    // the loop runs while next() gives Some(piece), and ends on None
    while let Some(piece) = parts.next() {
        println!("    status {index}: {piece}");
        if piece == "low" {
            low += 1;
        }
        index += 1;
    }
    println!("low battery reports: {low}");

    // Watch out: a used-up split stays used up
    assert_eq!(parts.next(), None);
    // Watch out: String::pop takes from the end, like TryPop
    let mut codes = String::from("OLK");
    let mut popped = String::new();
    while let Some(ch) = codes.pop() {
        popped.push(ch);
    }
    assert_eq!((popped.as_str(), codes.as_str()), ("KLO", ""));

    header();
}

// Code 8.13.4
fn header() {
    let message = "WX-07,ok,low";
    let mut fields = message.split(',');
    let mut count: u8 = 0;

    // take the station name once, then the rest in a loop
    if let Some(station) = fields.next() {
        println!("from {station}:");
    }
    while let Some(status) = fields.next() {
        count += 1;
        println!("    status {count}: {status}");
    }
}
