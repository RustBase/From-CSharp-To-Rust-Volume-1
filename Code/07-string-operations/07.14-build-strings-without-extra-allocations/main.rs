// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.14.2
fn main() {
    let ticket_id = "TCK-00042";
    let status = "OPEN";
    let subject = "  3階のプリンター 故障  ";

    // trim and a range return views of subject: no copy
    let trimmed = subject.trim();
    let end = trimmed.find(' ').unwrap_or(trimmed.len());
    let first_word = &trimmed[..end];

    // reserve the bytes once, then copy each piece in
    let total = ticket_id.len() + 2 + status.len() + 2 + first_word.len();
    let mut label = String::with_capacity(total);
    label.push_str(ticket_id);
    label.push_str(" [");
    label.push_str(status);
    label.push_str("] ");
    label.push_str(first_word);
    println!("label: {label}");

    // Takeaway: first_word points into subject, at byte 2
    assert!(std::ptr::eq(first_word.as_ptr(), subject[2..].as_ptr()));
    // Takeaway: nothing grew
    assert_eq!(label.capacity(), total);
    // Watch out: the capacity counts bytes: 39, where C# needs 25 chars
    assert_eq!(total, 39);
    assert_eq!(label.chars().count(), 25);
    // Watch out: String::new starts with no room
    assert_eq!(String::new().capacity(), 0);
    // Watch out: make_ascii_uppercase changes the bytes in place
    let mut state = String::from("open");
    let before = state.capacity();
    state.make_ascii_uppercase();
    assert_eq!((state.as_str(), state.capacity()), ("OPEN", before));

    formatted();
}

// Code 7.14.4
use std::fmt::Write;

fn formatted() {
    let ticket_number: u32 = 42;
    let floor: u8 = 3;

    // write! formats straight into a String reserved up front
    let mut written = String::with_capacity(32);
    write!(written, "TCK-{ticket_number:05} floor {floor}").unwrap();
    println!("written: {written}");

    // Takeaway: still the one allocation
    assert_eq!(written.capacity(), 32);
}
