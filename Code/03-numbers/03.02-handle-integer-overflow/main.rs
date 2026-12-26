// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.2.2
fn main() {
    let battery: u8 = 73;
    let top_up: u8 = 20;
    // 73 + 200 = 273, past u8::MAX
    let faulty_charge: u8 = 200;

    // checked_add gives None when the sum does not fit
    match battery.checked_add(top_up) {
        Some(total) => println!("checked: {total}"),
        None => println!("checked: charge rejected, it would pass 255"),
    }
    match battery.checked_add(faulty_charge) {
        Some(total) => println!("checked: {total}"),
        None => println!("checked: charge rejected, it would pass 255"),
    }
    // wrapping_add goes round past 255, like unchecked
    let wrapped = battery.wrapping_add(faulty_charge);
    println!("wrapping: {wrapped}");
    // saturating_add stops at u8::MAX
    let capped = battery.saturating_add(faulty_charge);
    println!("saturating: {capped}");

    // Takeaway: checked_add gives Some(93) and None
    assert_eq!(battery.checked_add(top_up), Some(93));
    assert_eq!(battery.checked_add(faulty_charge), None);
    // Takeaway: 273 wraps to 273 - 256 = 17, and saturates at 255
    assert_eq!(wrapped, 17);
    assert_eq!(273 - 256, 17);
    assert_eq!(capped, u8::MAX);
    // Takeaway: the methods work in the u8 itself
    let _: u8 = wrapped;
    let _: u8 = capped;
    // Watch out: going below zero is overflow too
    assert_eq!(battery.checked_sub(80), None);
    assert_eq!(battery.saturating_sub(80), 0);
    assert_eq!(battery.wrapping_sub(80), 249);
    // Watch out: overflowing_add gives the wrapped value and a flag
    assert_eq!(battery.overflowing_add(faulty_charge), (17, true));
    assert_eq!(battery.overflowing_add(top_up), (93, false));
}

// Code 3.2.3
// shown in the recipe; it would panic in a debug build if run
#[allow(dead_code)]
fn plain_add() {
    let mut battery: u8 = 73;
    let faulty_charge: u8 = 200;
    // C# stores 17 here without a word
    battery += faulty_charge;
    println!("battery: {battery}");
}
