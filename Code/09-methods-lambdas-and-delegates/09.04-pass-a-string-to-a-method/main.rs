// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.4.2
fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn loyalty_card(name: String) -> String {
    let mut card = name;
    card.push_str(" (gold)");
    card
}

fn main() {
    greet("Mary");
    let customer = String::from("Mary");
    greet(&customer);
    let card = loyalty_card(customer);
    println!("card: {card}");
    let regular = String::from("John Smith");
    let regular_card = loyalty_card(regular.clone());
    println!("{regular} keeps the name, card: {regular_card}");

    // Takeaway: the clone left regular as it was
    assert_eq!(regular, "John Smith");
    assert_eq!(regular_card, "John Smith (gold)");
}
