// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.11.2
fn main() {
    let emoji = '🎉';
    let kanji = '東';

    // a char is the whole character, as a Rune is
    let code_point = emoji as u32;
    println!("{emoji} as one character: code point {code_point}");

    // len_utf8 and len_utf16 give its size in each encoding
    let emoji_bytes = emoji.len_utf8();
    let emoji_units = emoji.len_utf16();
    println!("{emoji}: {emoji_bytes} bytes, {emoji_units} UTF-16 units");
    let kanji_bytes = kanji.len_utf8();
    let kanji_units = kanji.len_utf16();
    println!("{kanji}: {kanji_bytes} bytes, {kanji_units} UTF-16 unit");

    // Takeaway: 4 and 2 for the emoji, 3 and 1 for the kanji
    assert_eq!((emoji_bytes, emoji_units), (4, 2));
    assert_eq!((kanji_bytes, kanji_units), (3, 1));
    // Watch out: a string cannot be cut inside a character
    assert!(!"🎉".is_char_boundary(1));
    assert!("🎉".is_char_boundary(4));
    // Watch out: the flag of Japan is two chars, 8 bytes
    let flag = "🇯🇵";
    assert_eq!(flag.chars().count(), 2);
    assert_eq!(flag.len(), 8);

    utf16_units();
}

// Code 5.11.4
fn utf16_units() {
    let badge_line = "東京 🎉";

    // encode_utf16 gives the UTF-16 units that C# stores
    let unit_count = badge_line.encode_utf16().count();
    println!("{badge_line} in UTF-16: {unit_count} units");
    let high_surrogate = "🎉".encode_utf16().next().unwrap_or(0);
    let low_surrogate = "🎉".encode_utf16().nth(1).unwrap_or(0);
    println!("🎉 in UTF-16: {high_surrogate} and {low_surrogate}");
    // half a pair can be a u16, never a char
    match char::from_u32(high_surrogate as u32) {
        Some(half) => println!("{high_surrogate} on its own: {half}"),
        None => println!("{high_surrogate} on its own: not a character"),
    }

    // Takeaway: 4 chars, 5 UTF-16 units, 11 bytes; the low half is no char
    assert_eq!(badge_line.chars().count(), 4);
    assert_eq!(badge_line.len(), 11);
    assert_eq!(char::from_u32(low_surrogate as u32), None);
}
