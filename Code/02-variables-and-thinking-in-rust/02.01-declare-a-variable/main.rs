// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.1.2
use std::any::type_name_of_val;

fn main() {
    let station = "Hilltop";
    let temperature = 21.5;
    let humidity: u8 = 63;
    let mut readings = 4;

    println!("{station}: {temperature} C, humidity {humidity}%");
    println!("readings: {readings}");
    // one more reading arrives
    readings = readings + 1;
    println!("readings now: {readings}");

    // Takeaway 1: with no type written, the types are &str, f64 and i32
    assert_eq!(type_name_of_val(&station), "&str");
    assert_eq!(type_name_of_val(&temperature), "f64");
    assert_eq!(type_name_of_val(&readings), "i32");
    // Takeaway 2: the written type u8 replaces the default i32
    assert_eq!(type_name_of_val(&humidity), "u8");
    // Takeaway 3: the let mut variable went from 4 to 5
    assert_eq!(readings, 5);

    // Watch out: a literal's type can come from a later line
    let small = 4;
    let byte_value: u8 = small;
    assert_eq!(type_name_of_val(&small), "u8");
    assert_eq!(byte_value, 4);

    declare_now_assign_later();
}

// Code 2.1.4
fn declare_now_assign_later() {
    let humidity: u8 = 63;

    let band;
    if humidity > 60 {
        band = "humid";
    } else {
        band = "dry";
    }
    println!("humidity {humidity}%: {band}");

    // Takeaway 4: band needed no type; it is a &str from the assignments
    assert_eq!(type_name_of_val(&band), "&str");
    // Takeaway 5: an if with an else gives the value directly
    let band_now = if humidity > 60 { "humid" } else { "dry" };
    assert_eq!(band_now, band);
}
