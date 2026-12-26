// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.10.2
fn main() {
    let seat = 'B';
    let kanji = '東';
    let emoji = '🎉';

    // as u32 gives the code point of any char
    let seat_code = seat as u32;
    let kanji_code = kanji as u32;
    let emoji_code = emoji as u32;
    println!("seat {seat} is code point {seat_code}");
    println!("{kanji} is code point {kanji_code}");
    println!("{emoji} is code point {emoji_code}");

    // only a u8 casts to a char
    let letter = 65_u8 as char;
    println!("65 as a char: {letter}");

    // Takeaway: 66, 26481 and 127881
    assert_eq!((seat_code, kanji_code, emoji_code), (66, 26481, 127881));
    assert_eq!(char::from(65_u8), 'A');
    // Watch out: to_digit refuses a letter, where 'B' - '0' gives 18
    assert_eq!('4'.to_digit(10), Some(4));
    assert_eq!(seat.to_digit(10), None);
    assert_eq!(char::from_digit(2, 10), Some('2'));
    // Watch out: as u8 keeps only the low byte, silently
    assert_eq!(emoji as u8, 0x89);
    assert!(u8::try_from(emoji).is_err());

    from_number();
}

// Code 5.10.4
fn from_number() {
    let seat_value: u32 = 66;
    let lone_surrogate: u32 = 0xD800;

    // from_u32 checks the number and returns an Option
    match char::from_u32(seat_value + 1) {
        Some(next_seat) => println!("next seat after B: {next_seat}"),
        None => println!("next seat after B: none"),
    }
    match char::from_u32(127881) {
        Some(badge) => println!("code point 127881: {badge}"),
        None => println!("code point 127881: none"),
    }
    match char::from_u32(lone_surrogate) {
        Some(half) => println!("code point {lone_surrogate}: {half}"),
        None => println!("code point {lone_surrogate}: not a character"),
    }

    // Takeaway: above 0x10FFFF is None too, and try_from agrees
    assert_eq!(char::from_u32(0x110000), None);
    assert!(char::try_from(lone_surrogate).is_err());
}
