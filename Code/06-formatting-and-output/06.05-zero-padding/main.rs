// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.5.2
fn main() {
    let invoice_number: u32 = 42;
    println!("Invoice: INV-{invoice_number:05}");
    let code = format!("{invoice_number:05}");
    println!("Code: {code}");

    // Watch out: the width includes the sign
    let balance: i32 = -42;
    assert_eq!(format!("{balance:05}"), "-0042");
    assert_eq!(format!("{balance:06}"), "-00042");
    // Watch out: a float pads like an integer
    assert_eq!(format!("{:05}", 2.5), "002.5");
    // Watch out: zeros go after the sign, and an arrow is ignored
    assert_eq!(format!("{:+05}", 42), "+0042");
    assert_eq!(format!("{:<05}", 42), "00042");
    // Watch out: a 0 does nothing for text; the fill does
    assert_eq!(format!("{:05}", "42"), "42   ");
    assert_eq!(format!("{:0>5}", "42"), "00042");
    float_field();
    width_from_a_variable();
}

// Code 6.5.4
fn float_field() {
    let total: f64 = 190.0;
    println!("Total: {total:08.2}");
}

// Code 6.5.6
fn width_from_a_variable() {
    let invoice_number: u32 = 42;
    let digits: usize = 8;
    println!("Archive: {invoice_number:0digits$}");
}
