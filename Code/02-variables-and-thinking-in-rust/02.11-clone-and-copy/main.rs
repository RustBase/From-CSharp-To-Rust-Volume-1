// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.11.2
fn main() {
    let name = String::from("John");
    // a new String with its own copy of the text
    let mut signature = name.clone();
    signature.push_str(" Smith");
    println!("name: {name}");
    println!("signature: {signature}");

    // Takeaway: the clone changed alone; name kept its text
    assert_eq!(name, "John");
    assert_eq!(signature, "John Smith");
    // Takeaway: a fresh clone is equal, but in a different place
    let fresh = name.clone();
    assert!(fresh == name);
    assert!(!std::ptr::eq(fresh.as_str(), name.as_str()));

    // Watch out: String::from gives an owned, changeable text
    let word = "John";
    let mut owned = String::from(word);
    owned.push_str(" Smith");
    assert_eq!(owned, "John Smith");

    copy_types();
}

// Code 2.11.4
fn copy_types() {
    // f64 is Copy: assignment copies the value
    let temperature = 21.5;
    let mut reading = temperature;
    reading += 0.5;
    println!("temperature: {temperature}, reading: {reading}");

    // &str is Copy: assignment copies the borrow, not the text
    let city = "Lisbon";
    let station = city;
    println!("city: {city}, station: {station}");

    // Takeaway: changing the copy left the original alone
    assert_eq!(temperature, 21.5);
    assert_eq!(reading, 22.0);
    // Takeaway: both &str names point at one text
    assert!(std::ptr::eq(city, station));
    // Takeaway: bool and char copy too
    let humid = true;
    let also_humid = humid;
    assert_eq!(humid, also_humid);
    let unit = 'C';
    let same_unit = unit;
    assert_eq!(unit, same_unit);
}
