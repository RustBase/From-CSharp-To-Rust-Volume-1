// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.1.2
fn line_total(price: u32, quantity: u8) -> u32 {
    price * u32::from(quantity)
}

fn order_total(lattes: u8, espressos: u8) -> u32 {
    line_total(340, lattes) + line_total(250, espressos)
}

fn main() {
    let latte: u32 = 340;
    let quantity: u8 = 2;
    println!("2 lattes: {}", line_total(latte, quantity));
    println!("3 espressos: {}", line_total(250, 3));
    println!("order: {}", order_total(2, 3));

    // Takeaway: the arguments became u32 and u8 at the call
    assert_eq!(line_total(latte, quantity), 680);
    early_return_or_nothing();
}

// Code 9.1.4
fn apply_discount(price: u32, percent: u8) -> u32 {
    if percent >= 100 {
        return 0;
    }
    price - price * u32::from(percent) / 100
}

fn print_receipt(customer: &str, total: u32) {
    println!("receipt for {customer}: {total} cents");
}

fn early_return_or_nothing() {
    let latte: u32 = 340;
    println!("10% off: {}", apply_discount(latte, 10));
    println!("100% off: {}", apply_discount(latte, 100));
    print_receipt("Mary", apply_discount(latte, 10));

    // Watch out: a call to a function with no arrow gives (), a value
    let nothing = drop(String::from("Mary"));
    assert_eq!(nothing, ());
}
