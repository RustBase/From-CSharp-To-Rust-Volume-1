// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.11.2
fn main() {
    let code = "TCK-00042";
    let note = "修理済み 🎉";

    // walk the characters from the end and gather them into a String
    let reversed: String = code.chars().rev().collect();
    println!("code reversed: {reversed}");
    let reversed_note: String = note.chars().rev().collect();
    println!("note reversed: {reversed_note}");

    // Takeaway: the emoji stays whole, and twice gives the original
    assert!(reversed_note.starts_with('🎉'));
    let again: String = reversed.chars().rev().collect();
    assert_eq!(again, code);
    // Watch out: a combining mark moves to the other side of its kana
    let combined = "か\u{3099}";
    let flipped: String = combined.chars().rev().collect();
    assert_eq!(flipped, "\u{3099}か");
}
