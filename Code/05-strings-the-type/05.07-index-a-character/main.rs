// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.7.2
fn main() {
    let sign = "Rust 東京";
    // match: Rust's switch expression with patterns (section 8.2)
    match sign.chars().next() {
        Some(first) => println!("first letter: {first}"),
        None => println!("first letter: none"),
    }
    match sign.chars().last() {
        Some(last) => println!("last letter: {last}"),
        None => println!("last letter: none"),
    }

    // Takeaway: an empty string has no first letter
    assert_eq!("".chars().next(), None);
    nth_character();
    bytes();
}

// Code 5.7.4
fn nth_character() {
    let sign = "Rust 東京";
    let sixth: char = sign.chars().nth(5).unwrap_or('?');
    let seventh: char = sign.chars().nth(6).unwrap_or('?');
    println!("index 5: {sixth}, index 6: {seventh}");
    match sign.chars().nth(10) {
        Some(past_end) => println!("index 10: {past_end}"),
        None => println!("index 10: none"),
    }
}

// Code 5.7.6
fn bytes() {
    let sign = "Rust 東京";
    let first_byte: u8 = sign.as_bytes()[0];
    let sixth_byte: u8 = sign.as_bytes()[5];
    println!("byte 0: {first_byte}, byte 5: {sixth_byte}");

    // Watch out: 東 is three bytes, and get gives None past the end
    assert_eq!(&sign.as_bytes()[5..8], "東".as_bytes());
    assert_eq!(sign.len(), 11);
    assert_eq!(sign.as_bytes().get(20), None);
    // Watch out: a Rust char holds the whole 𠮷
    assert_eq!("𠮷".chars().next(), Some('𠮷'));
}
