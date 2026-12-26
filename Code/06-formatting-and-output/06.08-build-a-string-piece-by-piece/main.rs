// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.8.2
use std::fmt::Write;

fn main() {
    let customer = "喫茶さくら";
    let invoice_number: u32 = 42;
    let vat_rate = 0.23;

    // with_capacity reserves room, as new StringBuilder(256) does
    let mut invoice = String::with_capacity(256);
    // writeln! formats straight into the String and adds \n
    writeln!(invoice, "Invoice {invoice_number:05} for {customer}").unwrap();
    writeln!(invoice, "{:<10}{:>3}{:>8.2}", "Beans", 3_u8, 12.5).unwrap();
    writeln!(invoice, "{:<10}{:>3}{:>8.2}", "Filters", 10_u8, 0.35).unwrap();
    writeln!(invoice, "{:<10}{:>3}{:>8.2}", "Grinder", 1_u8, 149.0).unwrap();
    // write! adds no newline
    write!(invoice, "VAT {:.0}%", vat_rate * 100.0).unwrap();
    invoice.push('\n');
    print!("{invoice}");

    // Takeaway: push_str(&format!(...)) builds the same text
    let mut rebuilt = String::new();
    rebuilt.push_str(&format!("Invoice {invoice_number:05} for {customer}\n"));
    rebuilt.push_str(&format!("{:<10}{:>3}{:>8.2}\n", "Beans", 3_u8, 12.5));
    rebuilt.push_str(&format!("{:<10}{:>3}{:>8.2}\n", "Filters", 10_u8, 0.35));
    rebuilt.push_str(&format!("{:<10}{:>3}{:>8.2}\n", "Grinder", 1_u8, 149.0));
    rebuilt.push_str(&format!("VAT {:.0}%\n", vat_rate * 100.0));
    assert_eq!(rebuilt, invoice);
    assert!(invoice.capacity() >= 256);
    // Watch out: writeln! ends a line with \n on every system
    assert!(invoice.ends_with("VAT 23%\n"));
    assert!(!invoice.contains('\r'));
}
