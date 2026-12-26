// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.3.2
fn main() {
    let customer = "喫茶さくら";
    let title = format!(" {customer} ");
    println!("|{:*^30}|", title);

    // Takeaway: the extra fill character goes on the right
    assert_eq!(format!("{:*^4}", "a"), "*a**");
    table();
    total_line();
}

// Code 6.3.4
fn table() {
    println!("|{:<15}{:>5}{:>10}|", "Item", "Qty", "Price");
    println!("|{:<15}{:>5}{:>10}|", "Espresso beans", 3_u8, 12.5);
    println!("|{:<15}{:>5}{:>10}|", "Filter papers", 10_u8, 0.35);
    println!("|{:<15}{:>5}{:>10}|", "Grinder", 1_u8, 149.0);

    // Watch out: with no arrow, text goes left and numbers right
    assert_eq!(format!("{:10}", "Grinder"), "Grinder   ");
    assert_eq!(format!("{:10}", 149), "       149");
    // Watch out: the width is a minimum
    assert_eq!(format!("{:>5}", "Espresso beans"), "Espresso beans");
    // Watch out: Rust counts 𠮷 as one char
    assert_eq!(format!("{:>4}", "𠮷"), "   𠮷");
}

// Code 6.3.6
fn total_line() {
    let total: f64 = 190.0;
    let width: usize = 10;
    println!("|{:<20}{:>width$}|", "Total", total);
}
