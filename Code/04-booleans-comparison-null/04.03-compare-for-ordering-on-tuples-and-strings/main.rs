// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.3.2
use std::cmp::Ordering;

fn main() {
    // delivery slots: (day, hour)
    let slot: (u8, u8) = (3, 14);
    let other_slot: (u8, u8) = (3, 9);

    // < and > work on tuples directly
    let slot_later = if slot > other_slot { "yes" } else { "no" };
    println!("slot is later: {slot_later}");
    // cmp names the answer: Less, Equal or Greater
    let order = slot.cmp(&other_slot);
    let word = if order == Ordering::Less {
        "before"
    } else if order == Ordering::Greater {
        "after"
    } else {
        "at the same time as"
    };
    println!("slot comes {word} the other slot");
    let earliest = slot.min(other_slot);
    println!("earliest slot: ({}, {})", earliest.0, earliest.1);

    // Takeaway: the first values tie, the second decide
    assert_eq!(order, Ordering::Greater);
    assert!((2, 23) < (3, 0));
    // Watch out: an Ordering is not a number
    assert!(order.is_gt());
    assert_eq!(order as i8, 1);
    assert_eq!(Ordering::Less as i8, -1);
    // Watch out: f64 has < and partial_cmp, but no cmp
    let weight: f64 = 2.4;
    assert!(weight > 1.5);
    assert_eq!(weight.partial_cmp(&1.5), Some(Ordering::Greater));
    assert_eq!(f64::NAN.partial_cmp(&1.5), None);
    let missing = f64::NAN;
    assert!(!(missing < 1.5) && !(missing > 1.5));
    assert_eq!(weight.total_cmp(&1.5), Ordering::Greater);

    codes();
}

// Code 4.3.4
fn codes() {
    let code = "PX-4821";
    let other_code = "PX-0917";

    // strings compare by their bytes
    let code_first = if code < other_code { "yes" } else { "no" };
    println!("code sorts first: {code_first}");
    println!("first code: {}", code.min(other_code));

    // Watch out: uppercase ASCII comes before lowercase
    assert!("PX-4821" < "px-1093");
    // Watch out: digits in text compare as characters
    assert!("PX-10000" < "PX-9");
}
