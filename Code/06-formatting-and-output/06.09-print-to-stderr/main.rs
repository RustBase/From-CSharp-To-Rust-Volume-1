// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.9.2
fn main() {
    let customer = "喫茶さくら";
    let invoice_number: u32 = 42;
    let vat_number = "";
    let lines_checked: u8 = 3;

    // the invoice is the result: stdout
    println!("Invoice {invoice_number:05} for {customer}");
    println!("row: {:<10}{:>3}{:>8.2}", "Beans", 3_u8, 12.5);
    println!("row: {:<10}{:>3}{:>8.2}", "Filters", 10_u8, 0.35);
    println!("row: {:<10}{:>3}{:>8.2}", "Grinder", 1_u8, 149.0);

    // warnings and progress: stderr
    if vat_number.is_empty() {
        eprintln!("warning: no VAT number for {customer}");
    }
    eprint!("checked {lines_checked} lines");
    eprintln!(", done");

    // Takeaway: the same format language as format!
    let warning = format!("warning: no VAT number for {customer}");
    assert_eq!(warning, "warning: no VAT number for 喫茶さくら");
}
