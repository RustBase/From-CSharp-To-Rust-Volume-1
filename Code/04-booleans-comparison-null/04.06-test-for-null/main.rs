// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.6.2
fn main() {
    let tracking_code = "PX-4821";
    let phone: Option<&str> = Some("555 0100");
    let safe_place: Option<&str> = None;

    let has_phone = if phone.is_some() { "yes" } else { "no" };
    println!("phone on file: {has_phone}");
    let has_safe_place = if safe_place.is_none() { "no" } else { "yes" };
    println!("safe place on file: {has_safe_place}");

    // match tests and takes the text out in one step
    match phone {
        Some(number) => println!("text {number} about {tracking_code}"),
        None => println!("no number to text about {tracking_code}"),
    }
    match safe_place {
        Some(place) => println!("leave {tracking_code} at: {place}"),
        None => println!("no safe place: return {tracking_code} to the depot"),
    }

    // Takeaway: == None gives the same answer as is_none
    assert_eq!(safe_place == None, safe_place.is_none());
    assert_eq!(phone != None, phone.is_some());
    // Watch out: Some("") is a value, not None
    let cleared: Option<&str> = Some("");
    assert!(cleared.is_some());
    // Watch out: unwrap_or gives text that prints
    assert_eq!(safe_place.unwrap_or("none"), "none");
}
