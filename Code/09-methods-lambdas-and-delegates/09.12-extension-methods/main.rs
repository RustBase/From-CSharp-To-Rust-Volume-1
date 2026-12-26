// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.12.2
fn main() {
    let full: u32 = 12;
    // div_ceil divides and rounds up; it is u32's own method
    println!("{full} cups need {} boxes", full.div_ceil(6));
    let fills = if full.is_multiple_of(6) { "yes" } else { "no" };
    println!("{full} cups fill every box: {fills}");
    // pow raises to a whole power, with no trip through a double
    let side: u32 = 6;
    println!("a tray of 6 by 6 holds {} cups", side.pow(2));

    // Takeaway: a method is also callable as a function on the type
    assert_eq!(u32::div_ceil(full, 6), full.div_ceil(6));

    own();
}

// Code 9.12.4
const CUPS_PER_BOX: u32 = 6;

// the C# method without the this, and without a class around it
fn boxes(cups: u32) -> u32 {
    (cups + CUPS_PER_BOX - 1) / CUPS_PER_BOX
}

fn own() {
    let cups: u32 = 14;
    println!("{cups} cups need {} boxes", boxes(cups));

    // Watch out: the hand-written rounding overflows near the top
    assert_eq!(u32::MAX.checked_add(CUPS_PER_BOX - 1), None);
    assert_eq!(u32::MAX.div_ceil(CUPS_PER_BOX), 715_827_883);
}
