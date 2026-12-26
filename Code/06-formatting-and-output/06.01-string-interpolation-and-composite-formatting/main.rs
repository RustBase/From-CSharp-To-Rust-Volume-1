// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.1.2
fn main() {
    let customer = "喫茶さくら";
    let invoice_number: u32 = 42;
    let heading = format!("Invoice {invoice_number} for {customer}");
    println!("inline: {heading}");

    // Takeaway: format! returns a String
    let _: &String = &heading;
    positional();
    named();
}

// Code 6.1.4
fn positional() {
    let customer = "喫茶さくら";
    let invoice_number: u32 = 42;
    let positional = format!("Invoice {} for {}", invoice_number, customer);
    println!("positional: {positional}");
    let reused = format!("{0}, {1}, {0}", customer, invoice_number);
    println!("reused: {reused}");

    // Takeaway: {} and {0} {1} give the same text
    let indexed = format!("Invoice {0} for {1}", invoice_number, customer);
    assert_eq!(indexed, positional);
}

// Code 6.1.6
fn named() {
    let invoice_number: u32 = 42;
    let quantity: u8 = 3;
    let price: f64 = 12.5;
    let line = format!(
        "{quantity} x {price} = {amount}",
        amount = f64::from(quantity) * price
    );
    println!("line: {line}");
    let braces = format!("{{{invoice_number}}}");
    println!("braces: {braces}");
}
