// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.5.2
fn main() {
    let fields = "Mary Smith\n東京";
    println!("fields:\n{fields}");
    let speech = "\"Welcome to Rust Meetup\", said Mary";
    println!("speech: {speech}");
    let folder = "C:\\badges\\meetup";
    println!("folder: {folder}");
    // Check: run the other sections
    unicode();
    hex();
}

// Code 5.5.4
fn unicode() {
    let city = "\u{6771}\u{4EAC}";
    let rare = "\u{20BB7}";
    let price = "\u{a5}500";
    println!("city: {city}, rare: {rare}, price: {price}");

    // Takeaway: one escape per code point, any spelling of the digits
    assert_eq!(city, "東京");
    assert_eq!("\u{A5}", "\u{00a5}");
    assert_eq!(rare.chars().count(), 1);
}

// Code 5.5.6
fn hex() {
    let seat = "\x4212";
    println!("seat: {seat}");
    let escape = "\x1b";
    println!("escape length: {}", escape.len());

    // Takeaway: \x reads exactly two hex digits
    assert_eq!(seat, "B12");
    assert_eq!(seat.len(), 3);
}
