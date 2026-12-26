// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.3.2
fn main() {
    let subject = "Printer on floor 3 not working!!";
    let about_printer = subject.starts_with("Printer");
    println!("about a printer: {}", if about_printer { "yes" } else { "no" });
    let has_floor = subject.contains("floor");
    println!("mentions a floor: {}", if has_floor { "yes" } else { "no" });
    let has_scanner = subject.contains("scanner");
    println!("mentions a scanner: {}", if has_scanner { "yes" } else { "no" });

    // Takeaway: case matters, and an empty pattern always matches
    assert!(!subject.contains("printer"));
    assert!(subject.starts_with("") && subject.contains(""));
    other_patterns();
    find_either_end();
    byte_positions();
    count();
}

// Code 7.3.4
fn other_patterns() {
    let subject = "Printer on floor 3 not working!!";
    let shouting = subject.ends_with('!');
    println!("ends with '!': {}", if shouting { "yes" } else { "no" });
    let has_digit = subject.contains(char::is_numeric);
    println!("contains a digit: {}", if has_digit { "yes" } else { "no" });
}

// Code 7.3.6
fn find_either_end() {
    let subject = "Printer on floor 3 not working!!";
    // match: Rust's switch expression with patterns (section 8.2)
    match subject.find("floor") {
        Some(position) => println!("floor at {position}"),
        None => println!("floor: not found"),
    }
    match subject.rfind('!') {
        Some(position) => println!("last '!' at {position}"),
        None => println!("last '!': not found"),
    }
    match subject.find("scanner") {
        Some(position) => println!("scanner at {position}"),
        None => println!("scanner: not found"),
    }
}

// Code 7.3.8
fn byte_positions() {
    let note = "3階のプリンター";
    let byte_offset = note.find("プリンター").unwrap_or(0);
    let utf16_index = note[..byte_offset].encode_utf16().count();
    println!("printer: byte {byte_offset}, UTF-16 index {utf16_index}");
    println!("from there: {}", &note[byte_offset..]);

    // Watch out: rfind of an empty pattern is the length
    assert_eq!(note.rfind(""), Some(note.len()));
}

// Code 7.3.10
fn count() {
    let subject = "Printer on floor 3 not working!!";
    let marks = subject.matches('!').count();
    println!("'!' marks: {marks}");
    let letter_o = subject.matches("o").count();
    println!("letter 'o': {letter_o}");
    let letters = subject.matches(char::is_alphabetic).count();
    println!("letters: {letters}");

    // Watch out: matches do not overlap, and an empty pattern matches 4 times
    assert_eq!("!!!".matches("!!").count(), 1);
    assert_eq!("abc".matches("").count(), 4);
}
