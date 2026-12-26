// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.14.2
fn observer_or(name: &str, fallback: &str) -> String {
    if name.is_empty() { String::from(fallback) } else { String::from(name) }
}

fn main() {
    let name = String::from("Mary");
    // E0382 avoided: a borrow, not a move
    let observer = &name;
    println!("observer: {observer}, name: {name}");
    let mut note = String::from("Lisbon");
    let first = &note;
    // E0502 avoided: the last read comes before the change
    println!("first: {first}");
    note.push_str(" 21.5");
    // E0499 avoided: one &mut at a time
    let writer = &mut note;
    writer.push_str(" C");
    println!("note: {note}");
    let readings: u8 = 4;
    let temperature = 21.5;
    // E0308 and E0277 avoided: values of the right types
    println!("readings: {readings}, warmer: {}", temperature + 1.0);
    // E0106 avoided: the function returns a String it owns
    println!("on duty: {}", observer_or("", "John Smith"));

    // Takeaway: the borrows ended at their last use; the note grew twice
    assert_eq!(note, "Lisbon 21.5 C");
    // Takeaway: the returned String is the caller's own
    let on_duty: String = observer_or("Mary", "John Smith");
    assert_eq!(on_duty, "Mary");
    // Watch out: two variables of different number types need a conversion
    let total = readings as f64 + temperature;
    assert_eq!(total, 25.5);
}
