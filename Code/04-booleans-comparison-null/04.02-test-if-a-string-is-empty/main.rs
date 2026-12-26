// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.2.2
fn main() {
    // what the web form sent: always text, maybe only spaces
    let form_field = "   ";
    let note = "behind the blue gate";

    let field_empty = if form_field.is_empty() { "yes" } else { "no" };
    let field_blank = if form_field.trim().is_empty() { "yes" } else { "no" };
    println!("form field empty: {field_empty}, blank: {field_blank}");
    let note_empty = if note.is_empty() { "yes" } else { "no" };
    let note_blank = if note.trim().is_empty() { "yes" } else { "no" };
    println!("note empty: {note_empty}, blank: {note_blank}");

    // Takeaway: trim gives a view and leaves form_field as it was
    assert_eq!(form_field.trim(), "");
    assert_eq!(form_field.len(), 3);
    // Watch out: whitespace means Unicode whitespace
    assert!("\u{00A0}\u{3000}\t\n".trim().is_empty());
    assert!(!"\u{200B}".trim().is_empty());

    maybe_missing();
}

// Code 4.2.4
fn maybe_missing() {
    // parcel PX-4821 has no note at all; another note holds only spaces
    let safe_place: Option<&str> = None;
    let spaces: Option<&str> = Some("   ");

    // match takes the text out of Some, and says what None means
    let place_missing = match safe_place {
        Some(text) => text.is_empty(),
        None => true,
    };
    let spaces_missing = match spaces {
        Some(text) => text.trim().is_empty(),
        None => true,
    };
    let place_word = if place_missing { "yes" } else { "no" };
    let spaces_word = if spaces_missing { "yes" } else { "no" };
    println!("safe place missing or empty: {place_word}");
    println!("spaces note missing or blank: {spaces_word}");

    // Takeaway: Some("   ") is present and not empty, but blank
    assert!(spaces.is_some() && !spaces.unwrap_or("").is_empty());
    // Watch out: is_none alone misses an empty text
    let cleared: Option<&str> = Some("");
    assert!(!cleared.is_none());
    let cleared_missing = match cleared {
        Some(text) => text.is_empty(),
        None => true,
    };
    assert!(cleared_missing);
}
