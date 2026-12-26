// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

use std::io::Write;

// Code 6.2.2
fn main() {
    let customer = "喫茶さくら";
    let invoice_number: u32 = 42;
    let line_count: u8 = 3;
    println!("Invoice {invoice_number} for {customer}");
    println!();
    println!("Lines: {}", line_count);

    // Watch out: println! ends the line with \n on every system
    let mut buffer: Vec<u8> = Vec::new();
    writeln!(buffer, "Lines: {}", line_count).unwrap();
    assert_eq!(buffer, b"Lines: 3\n");
    total_line();
    thanks();
}

// Code 6.2.4
fn total_line() {
    let total: f64 = 190.0;
    print!("Total: ");
    print!("{total}");
    println!(" before tax");
}

// Code 6.2.6
fn thanks() {
    let customer = "喫茶さくら";
    let thanks = format!("Thank you, {customer}!");
    println!("message: {thanks}");
}
