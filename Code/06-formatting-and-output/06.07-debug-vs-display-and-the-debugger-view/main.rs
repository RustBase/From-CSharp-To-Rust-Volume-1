// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.7.2
fn main() {
    let customer = "喫茶さくら";
    let note = "Ring \"twice\"\nLeave at the door";
    let line: (u8, f64) = (3, 12.5);

    // {} is the view for users: the text itself
    println!("display: {customer}");
    println!("display: {note}");
    // {:?} is the view for programmers: quotes and escapes
    println!("debug: {customer:?}");
    println!("debug: {note:?}");
    // a tuple has only the debug view
    println!("debug: {line:?}");

    // Takeaway: an Option shows which case it is
    let invoice: Option<u32> = Some(42);
    let missing: Option<u32> = None;
    assert_eq!(format!("{invoice:?}"), "Some(42)");
    assert_eq!(format!("{missing:?}"), "None");
    // Takeaway: {:#?} spreads the same view over several lines
    assert_eq!(format!("{line:#?}"), "(\n    3,\n    12.5,\n)");
    // Watch out: a float's debug view keeps the decimal point
    let total = 189.0_f64;
    assert_eq!(format!("{total}"), "189");
    assert_eq!(format!("{total:?}"), "189.0");
    // Watch out: width goes before the ?
    assert_eq!(format!("{total:>8?}"), "   189.0");
    assert_eq!(format!("{total:?>8}"), "?????189");
}
