// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.6.2
fn main() {
    let red: u8 = 255;
    println!("Hex: {red:X}, lower: {red:x}, prefixed: {red:#x}");

    // Watch out: the prefix counts toward the width
    assert_eq!(format!("{red:#06x}"), "0x00ff");
    assert_eq!(format!("{red:#010b}"), "0b11111111");
    // Watch out: negative numbers show their two's complement bits
    assert_eq!(format!("{:x}", -1_i32), "ffffffff");
    assert_eq!(format!("{:x}", -1_i8), "ff");
    binary_and_octal();
    scientific();
}

// Code 6.6.4
fn binary_and_octal() {
    let red: u8 = 255;
    println!("Binary: {red:b}, 16 bits: {red:016b}");
    println!("Octal: {red:o}");
}

// Code 6.6.6
fn scientific() {
    let turnover: f64 = 1234567.891;
    println!("Turnover: {turnover:.3e}");
    let upper_case = format!("{turnover:.3E}");
    println!("Upper case: {upper_case}");

    // Watch out: Rust's full form is not C#'s
    assert_eq!(format!("{turnover:e}"), "1.234567891e6");
    assert_eq!(upper_case, "1.235E6");
    // Watch out: the bits of a float, as an integer
    assert_eq!(format!("{:x}", 1.0_f64.to_bits()), "3ff0000000000000");
}
