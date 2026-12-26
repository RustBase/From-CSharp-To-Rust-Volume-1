// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.8.2
fn main() {
    let city = "東京";
    let seat = 'B';

    // a String declared let mut changes in place
    let mut badge = String::from(city);
    badge.push(':');
    badge.push_str(" Mary");
    println!("built: {badge}");

    // insert and insert_str take a byte index
    badge.insert(0, seat);
    badge.insert_str(1, " | ");
    println!("with seat: {badge}");

    // Takeaway: the String is the finished text, no ToString needed
    assert_eq!(badge, "B | 東京: Mary");
    // Watch out: push takes any char, emoji included
    let mut party = String::from("Rust Meetup");
    party.push('🎉');
    assert_eq!(party, "Rust Meetup🎉");
    // Watch out: byte 1 of 東京 is inside 東, so insert(1, ..) would panic
    let place = String::from(city);
    assert!(!place.is_char_boundary(1));
    assert!(place.is_char_boundary(3));

    take_away();
}

// Code 5.8.4
fn take_away() {
    let mut line = String::from("B | 東京: Mary");

    line.push_str(" 🎉");
    println!("decorated: {line}");
    // pop removes the last char, the whole emoji
    match line.pop() {
        Some(removed) => println!("popped: {removed}"),
        None => println!("popped: nothing"),
    }
    // truncate keeps the first n bytes: 1 + 3 + 6
    line.truncate('B'.len_utf8() + " | ".len() + "東京".len());
    println!("truncated: {line}");
    line.clear();
    println!("cleared, length: {}", line.len());

    // Takeaway: 10 bytes kept, and clear keeps the memory
    assert_eq!("B | 東京".len(), 10);
    assert!(line.capacity() > 0);
    // Watch out: pop on an empty String gives None
    assert_eq!(line.pop(), None);
}
