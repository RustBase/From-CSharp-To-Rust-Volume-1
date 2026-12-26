// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.12.2
fn main() {
    // b"..." is the bytes of ASCII text, worked out by the compiler
    let prefix = b"RM";
    println!("prefix RM as bytes: {prefix:?}");
    let prefix_length = prefix.len();
    let first_byte = prefix[0];
    println!("length: {prefix_length}, first byte: {first_byte}");

    // b'R' is one byte, a u8
    let letter_byte = b'R';
    println!("byte for R: {letter_byte}");

    // beyond ASCII, each UTF-8 byte is written as \x
    let city_utf8 = b"\xE6\x9D\xB1\xE4\xBA\xAC";
    println!("東京 as UTF-8: {city_utf8:?}");

    // Takeaway: the same bytes as the text's own UTF-8
    assert_eq!(prefix, "RM".as_bytes());
    assert_eq!(city_utf8, "東京".as_bytes());
    assert_eq!(letter_byte, prefix[0]);
    assert_eq!('R' as u8, letter_byte);
    // Takeaway: b"RM" is a reference to a 2-byte array
    let typed: &[u8; 2] = prefix;
    assert_eq!(typed.len(), 2);
    // Watch out: in a byte string \x goes up to FF
    assert_eq!(b"\xFF".len(), 1);
}
