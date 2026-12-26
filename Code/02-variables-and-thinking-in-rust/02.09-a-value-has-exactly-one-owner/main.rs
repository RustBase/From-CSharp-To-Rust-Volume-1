// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.9.2
fn add_signature(mut message: String) -> String {
    // the function owns message now, so it may change it
    message.push_str(" (from Mary)");
    // the last line, with no semicolon, hands ownership back
    message
}

fn main() {
    let draft = String::from("Lunch at noon?");
    // a move: the text now belongs to outgoing, and draft is finished
    let outgoing = draft;
    println!("outgoing: {outgoing}");

    // the call moves outgoing into the function; the result comes back
    let signed = add_signature(outgoing);
    println!("signed: {signed}");

    // Takeaway: the function changed the text in place and returned it
    assert_eq!(signed, "Lunch at noon? (from Mary)");

    // Takeaway: a move copies no text; the new owner holds the same bytes
    let first = String::from("Lunch at noon?");
    let first_address = first.as_ptr();
    let second = first;
    assert_eq!(second.as_ptr(), first_address);

    // Takeaway: the function's parameter took the same bytes, and the
    // returned String still holds them when no reallocation was needed
    let mut roomy = String::with_capacity(64);
    roomy.push_str("Lunch at noon?");
    let roomy_address = roomy.as_ptr();
    let returned = add_signature(roomy);
    assert_eq!(returned.as_ptr(), roomy_address);

    // Watch out: numbers and quoted text copy, both names stay usable
    let count: u8 = 3;
    let other = count;
    assert_eq!(count + other, 6);
    let word = "Lunch";
    let same_word = word;
    assert_eq!(word, same_word);

    // Watch out: a moved-from let mut variable can take a new value
    let mut current = String::from("Lunch at noon?");
    let previous = current;
    current = String::from("Dinner at six?");
    assert_eq!(previous, "Lunch at noon?");
    assert_eq!(current, "Dinner at six?");
}
