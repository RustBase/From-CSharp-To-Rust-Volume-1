// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.9.2
fn main() {
    let label = "丘 ７";
    let mut letters: u8 = 0;

    // chars() hands out one Unicode character at a time
    for (index, ch) in label.chars().enumerate() {
        let letter = ch.is_alphabetic();
        let answer = if letter { "yes" } else { "no" };
        println!("    char {index}: [{ch}] letter: {answer}");
        if letter {
            letters += 1;
        }
    }
    println!("letters: {letters}");

    // Watch out: outside the BMP, one char is two UTF-16 units
    let rare_kanji = "丘 𠮷";
    assert_eq!(rare_kanji.chars().count(), 3);
    assert_eq!(rare_kanji.encode_utf16().count(), 4);
    // Watch out: が typed as か plus a combining mark is two chars
    assert_eq!("か\u{3099}".chars().count(), 2);
    // Watch out: a byte turned into a char is the wrong character
    assert_eq!(0xe4_u8 as char, 'ä');

    bytes();
}

// Code 8.9.4
fn bytes() {
    let sign = "丘 ７";
    let mut outside_ascii: u8 = 0;

    // bytes() hands out the UTF-8 bytes the text is stored as
    for (index, utf8_byte) in sign.bytes().enumerate() {
        println!("    byte {index}: {utf8_byte:x}");
        if utf8_byte > 127 {
            outside_ascii += 1;
        }
    }
    println!("non-ASCII bytes: {outside_ascii}");
}
