// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.2.2
fn main() {
    // a literal: a view of text stored in the program
    let attendee: &str = "John";
    // text we own and can grow
    let mut full_name: String = String::from(attendee);
    full_name.push_str(" Smith");
    // a view of the String's own text, no copy
    let view: &str = full_name.as_str();
    // one whole character, 4 bytes
    let seat: char = 'B';
    let initial: char = 'あ';
    let rare: char = '𠮷';
    println!("attendee: {attendee}");
    println!("full name: {full_name}");
    println!("view: {view}");
    println!("seat: {seat}, initial: {initial}, rare: {rare}");

    // Takeaway: as_str points at the String's own bytes
    assert_eq!(view.as_ptr(), full_name.as_ptr());
    // Takeaway: a char is 4 bytes; in UTF-8 the sizes differ
    assert_eq!(std::mem::size_of::<char>(), 4);
    assert_eq!(
        (seat.len_utf8(), initial.len_utf8(), rare.len_utf8()),
        (1, 3, 4)
    );
    // Watch out: a &str copies, a String moves
    let also_attendee = attendee;
    assert_eq!(attendee, also_attendee);
    let badge_name = full_name;
    assert_eq!(badge_name, "John Smith");
}
