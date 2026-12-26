// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.4.2
fn main() {
    let subject = "Printer on floor 3 not working!!";
    let calmer = subject.replace("!!", "!");
    println!("calmer: {calmer}");
    let moved = subject.replace("floor 3", "floor 4");
    println!("moved: {moved}");
    let note = "3階のプリンター";
    println!("note: {}", note.replace("3階", "4階"));

    // Takeaway: subject is unchanged
    assert_eq!(subject, "Printer on floor 3 not working!!");
    // Watch out: an empty pattern matches between every character
    assert_eq!("abc".replace("", "-"), "-a-b-c-");
    // Watch out: no match still builds a new String
    let unchanged = subject.replace("scanner", "copier");
    assert_ne!(unchanged.as_ptr(), subject.as_ptr());
    first_only();
    remove_marks();
}

// Code 7.4.4
fn first_only() {
    let subject = "Printer on floor 3 not working!!";
    let first_only = subject.replacen('!', "?", 1);
    println!("first only: {first_only}");
    let no_match = subject.replacen("scanner", "copier", 1);
    println!("no match: {no_match}");
}

// Code 7.4.6
fn remove_marks() {
    let reply = "Printer fixed?!";
    let plain = reply.replace(['!', '?'], "");
    println!("plain: {plain}");
}
