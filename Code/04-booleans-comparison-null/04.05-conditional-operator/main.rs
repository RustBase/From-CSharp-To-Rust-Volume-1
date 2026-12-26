// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.5.2
fn main() {
    let delivered = false;
    let weight: f64 = 2.4;

    let label = if delivered { "delivered" } else { "in transit" };
    println!("status: {label}");
    // the braces mark each arm, so no parentheses are needed
    let fee = 3.0 + if weight > 2.0 { 1.5 } else { 0.0 };
    println!("fee: {fee}");
    // else if stands where C# nests ?:
    let size = if weight > 5.0 {
        "large"
    } else if weight > 2.0 {
        "medium"
    } else {
        "small"
    };
    println!("size: {size}");
    // no null: the missing arm is None, and the other is Some
    let driver_note = if delivered { None } else { Some("ring twice") };
    println!("driver note: {}", driver_note.unwrap_or("none"));

    // Takeaway: the note is an Option<&str>
    let _: Option<&str> = driver_note;
    assert_eq!(fee, 4.5);
    // Watch out: only the arm taken runs
    let failed_attempts: u8 = 0;
    let per_attempt = if failed_attempts == 0 { 0 } else { 12 / failed_attempts };
    assert_eq!(per_attempt, 0);
}
