// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.6.2
fn main() {
    let city = "東京";
    let rare = "𠮷";
    let city_bytes: usize = city.len();
    let rare_bytes: usize = rare.len();
    println!("bytes: city {city_bytes}, rare {rare_bytes}");

    // Takeaway: one kanji takes 3 bytes, 𠮷 takes 4
    assert_eq!('東'.len_utf8(), 3);
    assert_eq!('𠮷'.len_utf8(), 4);
    assert!(!city.is_empty());
    characters();
    utf16_units();
    every_field();
    combining();
}

// Code 5.6.4
fn characters() {
    let city = "東京";
    let rare = "𠮷";
    let city_chars = city.chars().count();
    let rare_chars = rare.chars().count();
    println!("characters: city {city_chars}, rare {rare_chars}");
}

// Code 5.6.6
fn utf16_units() {
    let city = "東京";
    let rare = "𠮷";
    let city_units = city.encode_utf16().count();
    let rare_units = rare.encode_utf16().count();
    println!("UTF-16 units: city {city_units}, rare {rare_units}");
}

// Code 5.6.8
fn every_field() {
    let fields = ["Mary", "東京", "Rust Meetup"];
    for index in 0..fields.len() {
        let field = fields[index];
        let unit_count = field.encode_utf16().count();
        let byte_count = field.len();
        let char_count = field.chars().count();
        let counts = format!(
            "UTF-16 {unit_count}, bytes {byte_count}, characters {char_count}"
        );
        println!("    field {index}: {field}: {counts}");
    }
}

// Check: the combining-mark claims
fn combining() {
    // Watch out: が as one char, and as か plus a combining mark
    let composed = "が";
    let decomposed = "か\u{3099}";
    assert_eq!((composed.chars().count(), composed.len()), (1, 3));
    assert_eq!((decomposed.chars().count(), decomposed.len()), (2, 6));
    assert!(composed != decomposed);
}
