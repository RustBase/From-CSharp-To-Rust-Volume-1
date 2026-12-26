// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.4.2
fn main() {
    let total: f64 = 190.0;
    let vat_rate: f64 = 0.23;
    let vat = total * vat_rate;
    println!("|{:<15}{:>10.2}|", "Espresso beans", 12.5);
    println!("|{:<15}{:>10.2}|", "Filter papers", 0.35);
    println!("|{:<15}{:>10.2}|", "Grinder", 149.0);
    let vat_label = format!("VAT {:.0}%", vat_rate * 100.0);
    println!("|{vat_label:<15}{vat:>10.2}|");

    // Watch out: a tie rounds to the even digit, as F2 does
    assert_eq!(format!("{:.2}", 0.125), "0.12");
    assert_eq!(format!("{:.0}", 2.5), "2");
    assert_eq!(format!("{:.0}", 3.5), "4");
    // Watch out: most decimals are not ties
    assert_eq!(format!("{:.1}", 0.35), "0.3");
    assert_eq!(format!("{:.1}", 0.45), "0.5");
    // Watch out: precision does nothing to an integer
    let quantity: u8 = 3;
    assert_eq!(format!("{quantity:.2}"), "3");
    assert_eq!(format!("{:.2}", f64::from(quantity)), "3.00");
    // Watch out: the Rust spellings of D8 and X
    assert_eq!(format!("{:08}", 314_u32), "00000314");
    assert_eq!(format!("{:X} {:x}", 141_u8, 141_u8), "8D 8d");
    decimals_from_a_variable();
    cut_text();
}

// Code 6.4.4
fn decimals_from_a_variable() {
    let vat: f64 = 190.0 * 0.23;
    let decimals: usize = 3;
    println!("VAT to {decimals} places: {vat:.decimals$}");
}

// Code 6.4.6
fn cut_text() {
    let item = "Espresso beans";
    println!("Short name: {item:.3}");
    let city = "東京都";
    println!("Short city: {city:.2}");
}
