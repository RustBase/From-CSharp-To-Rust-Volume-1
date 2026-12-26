// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.2.2
fn main() {
    let subject = "  Printer on floor 3 not working  ";
    println!("trim: [{}]", subject.trim());
    println!("trim_start: [{}]", subject.trim_start());
    println!("trim_end: [{}]", subject.trim_end());
    // ideographic spaces around the city
    let city = "\u{3000}東京\u{3000}";
    println!("city: [{}]", city.trim());

    // Takeaway: trim returns a view into the same text
    assert_eq!(subject.trim().as_ptr(), subject[2..].as_ptr());
    characters();
    prefix();
    fallback();
}

// Code 7.2.4
fn characters() {
    let note = "--urgent--";
    println!("one char: [{}]", note.trim_matches('-'));
    println!("start only: [{}]", note.trim_start_matches('-'));
    let flagged = "*-urgent-*";
    println!("two chars: [{}]", flagged.trim_matches(['-', '*']));

    // Watch out: the one-sided methods take text and remove whole repeats
    let dashes = "---urgent---";
    let start = dashes.trim_start_matches("--");
    assert_eq!(start, "-urgent---");
    assert_eq!(start.trim_end_matches("--"), "-urgent-");
}

// Code 7.2.6
fn prefix() {
    let ticket_id = "TCK-00042";
    // match: Rust's switch expression with patterns (section 8.2)
    match ticket_id.strip_prefix("TCK-") {
        Some(number) => println!("ticket number: {number}"),
        None => println!("ticket number: none"),
    }

    // Watch out: the match is exact
    assert_eq!("tck-00042".strip_prefix("TCK-"), None);
}

// Code 7.2.8
fn fallback() {
    let other_id = "INC-77";
    let other = other_id.strip_prefix("TCK-").unwrap_or(other_id);
    println!("other: {other}");
    let subject = "Printer on floor 3 not working!!";
    let calm = subject.strip_suffix("!!").unwrap_or(subject);
    println!("calm: {calm}");
    let digits = "00042".trim_start_matches('0');
    println!("digits: {digits}");

    // Watch out: strip_suffix removes once, trim_end_matches every repeat
    assert_eq!(subject.strip_suffix('!'), Some("Printer on floor 3 not working!"));
    assert_eq!(subject.trim_end_matches('!'), "Printer on floor 3 not working");
}
