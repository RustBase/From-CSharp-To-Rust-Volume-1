// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.13.2
fn main() {
    let humidity: u8 = 63;
    let temperature = 21.5;

    // if is an expression: each branch's last line is its value
    let band = if humidity > 60 { "humid" } else { "dry" };
    println!("band: {band}");

    // a block is an expression too; correction ends at its brace
    let feels_like = {
        let correction = 2.0;
        // no semicolon: this line is the block's value
        temperature + correction
    };
    println!("feels like: {feels_like}");

    // Takeaway: the block's value lives on after its helper is gone
    assert_eq!(feels_like, 23.5);
    // Takeaway: every branch is checked, and the other one gives its value
    let dry_humidity: u8 = 40;
    let dry_band = if dry_humidity > 60 { "humid" } else { "dry" };
    assert_eq!(dry_band, "dry");
    assert_eq!(band, "humid");

    conditions();
}

// Code 2.13.4
fn conditions() {
    let readings: u8 = 4;
    let humidity: u8 = 63;
    let gust: Option<u8> = Some(38);

    // a comparison gives a bool; no parentheses, and braces required
    if readings > 0 {
        println!("station has readings: yes");
    }
    let is_humid = humidity > 60;
    if is_humid {
        println!("humid: yes");
    }
    // a method that returns a bool, like HasValue
    if gust.is_some() {
        println!("gust reported: yes");
    }

    // Watch out: write the comparison; for a count, > 0 and != 0 agree
    assert_eq!(readings > 0, readings != 0);
    assert!(is_humid);
}
