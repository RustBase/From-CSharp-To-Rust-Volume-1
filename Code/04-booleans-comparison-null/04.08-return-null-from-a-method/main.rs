// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.8.2
// Option<&str> tells every caller that the answer may be missing
fn find_phone(tracking_code: &str) -> Option<&str> {
    if tracking_code == "PX-4821" {
        Some("+351 912 345 678")
    } else {
        None
    }
}

fn main() {
    let tracking_code = "PX-4821";
    let unknown_code = "PX-0000";

    // match takes the text out, and has to say what happens on None
    match find_phone(tracking_code) {
        Some(phone) => println!("{tracking_code}: call {phone}"),
        None => println!("{tracking_code}: no phone on file"),
    }
    match find_phone(unknown_code) {
        Some(phone) => println!("{unknown_code}: call {phone}"),
        None => println!("{unknown_code}: no phone on file"),
    }
    let phone_or_note = find_phone(unknown_code).unwrap_or("leave a card");
    println!("{unknown_code}: {phone_or_note}");

    // Takeaway: Some for a match, None for no match
    assert_eq!(find_phone(tracking_code), Some("+351 912 345 678"));
    assert_eq!(find_phone(unknown_code), None);
    // Takeaway: an early return gives the same answers
    assert_eq!(find_phone_early(tracking_code), find_phone(tracking_code));
    assert_eq!(find_phone_early(unknown_code), None);
    // Watch out: an empty text is a value, not None
    let empty: Option<&str> = Some("");
    assert!(empty.is_some());
    // Watch out: an owned String is returned when the text is built
    assert_eq!(build_phone("912 345 678"), Some(String::from("+351 912 345 678")));
}

// return early, like a guard clause that returns null
fn find_phone_early(tracking_code: &str) -> Option<&str> {
    if tracking_code != "PX-4821" {
        return None;
    }
    Some("+351 912 345 678")
}

fn build_phone(local_part: &str) -> Option<String> {
    let phone = format!("+351 {local_part}");
    Some(phone)
}
