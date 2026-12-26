// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.8.2
use std::fmt::Write;

fn main() {
    let customer = "喫茶さくら";
    let number: u32 = 42;
    let vat_rate = 0.23;

    // with_capacity reserves room, as new StringBuilder(256) does
    let mut invoice = String::with_capacity(256);
    // writeln! formats straight into the String and adds \n
    writeln!(invoice, "Invoice {number:05} for {customer}").unwrap();
    writeln!(invoice, "{:<10}{:>3}{:>8.2}", "Beans", 3_u8, 12.5).unwrap();
    writeln!(invoice, "{:<10}{:>3}{:>8.2}", "Filters", 10_u8, 0.35).unwrap();
    writeln!(invoice, "{:<10}{:>3}{:>8.2}", "Grinder", 1_u8, 149.0).unwrap();
    // write! adds no newline
    write!(invoice, "VAT {:.0}%", vat_rate * 100.0).unwrap();
    invoice.push('\n');
    print!("{invoice}");

    // Takeaway: push_str(&format!(...)) builds the same text
    let mut again = String::new();
    again.push_str(&format!("Invoice {number:05} for {customer}\n"));
    again.push_str(&format!("{:<10}{:>3}{:>8.2}\n", "Beans", 3_u8, 12.5));
    again.push_str(&format!("{:<10}{:>3}{:>8.2}\n", "Filters", 10_u8, 0.35));
    again.push_str(&format!("{:<10}{:>3}{:>8.2}\n", "Grinder", 1_u8, 149.0));
    again.push_str(&format!("VAT {:.0}%\n", vat_rate * 100.0));
    assert_eq!(again, invoice);
    assert!(invoice.capacity() >= 256);
    // Watch out: writeln! ends a line with \n on every system
    assert!(invoice.ends_with("VAT 23%\n"));
    assert!(!invoice.contains('\r'));
}
