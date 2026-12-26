// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.10.2
fn main() {
    let mut note = String::from("Mary: clear sky");

    // two shared borrows: both read the note, neither copies it
    let first = &note;
    let second = &note;
    println!("first reader: {first}");
    println!("second reader: {second}");

    // one mutable borrow: the readers are finished, so it may change note
    let writer = &mut note;
    writer.push_str(", 21.5 C");
    println!("after the edit: {note}");

    // Takeaway: the two readers looked at one text
    let first_reader = &note;
    let second_reader = &note;
    assert!(std::ptr::eq(first_reader, second_reader));
    assert_eq!(note, "Mary: clear sky, 21.5 C");

    // Watch out: a number changes through &mut with *
    let mut readings: u8 = 4;
    let counter = &mut readings;
    *counter += 1;
    assert_eq!(readings, 5);

    same_value_or_same_place();
}

// Code 2.10.4
use std::ptr;

fn same_value_or_same_place() {
    let note = String::from("Mary: clear sky");
    let copy = String::from("Mary: clear sky");
    // a second name for the same text is a borrow
    let view = &note;

    if note == copy {
        println!("note == copy: same text");
    }
    if !ptr::eq(&note, &copy) {
        println!("note and copy: different place");
    }
    if ptr::eq(view, &note) {
        println!("note and view: same place");
    }

    // Takeaway: == compares values, ptr::eq compares places
    assert!(note == copy);
    assert!(!ptr::eq(&note, &copy));
    assert!(ptr::eq(view, &note));
    // Watch out: == through a borrow still compares the text
    assert!(*view == copy);
    assert!(view == &copy);
}
