// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.4.2
fn main() {
    let tracking_code = "PX-4821";
    // a String: another type, holding the same text
    let scanned_code = String::from("PX-4821");
    let weight: f64 = 2.4;
    let scale_reading: f64 = 2.4;
    let attempts: Option<u8> = Some(2);
    let grams: u16 = 2400;

    // &str and String compare with each other
    let code_same = if tracking_code == scanned_code { "yes" } else { "no" };
    println!("scanned code matches: {code_same}");
    let weight_same = if weight == scale_reading { "yes" } else { "no" };
    println!("scale reading matches: {weight_same}");
    // an Option compares with an Option, so the Some is written out
    let two_attempts = if attempts == Some(2) { "yes" } else { "no" };
    println!("two attempts so far: {two_attempts}");
    // grams is converted by hand before it meets an f64
    let grams_kg = f64::from(grams) / 1000.0;
    let grams_same = if grams_kg == weight { "yes" } else { "no" };
    println!("{grams} g matches: {grams_same}");

    // Takeaway: != is the negation of ==, and None compares too
    assert!(attempts != Some(3) && attempts != None);
    assert!(scanned_code == tracking_code);
    // Watch out: a float compares with a float literal
    assert!(weight != 2.0);
    // Watch out: std::ptr::eq asks whether two references share a place
    assert!(!std::ptr::eq(&weight, &scale_reading));
    assert!(std::ptr::eq(&weight, &weight));

    nan();
}

// Code 4.4.4
fn nan() {
    let missing = f64::NAN;
    let also_missing = f64::NAN;

    // a NaN is not equal to anything, another NaN included
    let equal_sign = if missing == also_missing { "yes" } else { "no" };
    let nan_test = if missing.is_nan() { "yes" } else { "no" };
    println!("NaN == NaN: {equal_sign}, NaN test: {nan_test}");
}
