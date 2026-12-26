// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.10.2
// a comma every three digits, counted from the right
fn thousands(number: i64) -> String {
    if number < 0 {
        format!("-{}", thousands(-number))
    } else if number < 1000 {
        number.to_string()
    } else {
        format!("{},{:03}", thousands(number / 1000), number % 1000)
    }
}

fn main() {
    let turnover: f64 = 1234567.891;
    let refund: i32 = -1000;
    let invoice_count: u16 = 999;
    // round first: thousands groups whole numbers
    let whole = turnover.round() as i64;
    let cents = (turnover * 100.0).round() as i64;
    let with_cents = format!("{}.{:02}", thousands(cents / 100), cents % 100);
    println!("N0: {}", thousands(whole));
    println!("N2: {with_cents}");
    println!("refund: {}", thousands(i64::from(refund)));
    println!("invoices: {}", thousands(i64::from(invoice_count)));
    println!("right: [{with_cents:>15}]");

    // Takeaway: format! alone writes no separators
    assert_eq!(format!("{whole}"), "1234568");
    assert_eq!(thousands(1_000_004), "1,000,004");
    // Watch out: the cents trick breaks on a negative amount
    let refund_cents = (-1000.5_f64 * 100.0).round() as i64;
    let dollars = thousands(refund_cents / 100);
    let broken = format!("{}.{:02}", dollars, refund_cents % 100);
    assert_eq!(broken, "-1,000.-50");
    // Watch out: round sends 12.5 cents up, where N2 gives 0.12
    let tie = (0.125_f64 * 100.0).round() as i64;
    assert_eq!(tie, 13);
    assert_eq!(format!("{:.2}", 0.125_f64), "0.12");
}
