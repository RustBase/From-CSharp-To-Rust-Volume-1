// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.9.2
fn main() {
    let ticket_id = "TCK-00042";
    let wide = '３';
    let half = '½';

    // chars().next() gives the first character, if there is one
    let first = ticket_id.chars().next().unwrap_or(' ');
    let letter = first.is_alphabetic();
    println!("{first} is a letter: {}", if letter { "yes" } else { "no" });
    let upper = first.is_uppercase();
    println!("{first} is uppercase: {}", if upper { "yes" } else { "no" });
    let numeric = wide.is_numeric();
    println!("{wide} is numeric: {}", if numeric { "yes" } else { "no" });
    let fraction = half.is_numeric();
    println!("{half} is numeric: {}", if fraction { "yes" } else { "no" });
    let ascii = wide.is_ascii_digit();
    println!("{wide} is an ASCII digit: {}", if ascii { "yes" } else { "no" });

    // Takeaway: is_whitespace is IsWhiteSpace
    assert!(' '.is_whitespace() && '\u{3000}'.is_whitespace());
    // Takeaway: the kanji 三 is a letter in Unicode, not a number
    assert!('三'.is_alphabetic() && !'三'.is_numeric());
    // Watch out: to_digit and parse take ASCII digits only
    assert_eq!(wide.to_digit(10), None);
    assert!("３".parse::<u8>().is_err());

    number_check();
}

// Code 7.9.4
// a named test for all, which takes each char by value
fn is_digit(character: char) -> bool {
    character.is_ascii_digit()
}

fn number_check() {
    let typed = "7";
    let padded = " 7";
    let word = "seven";
    let big = "300";

    // is_ok keeps only whether parse worked
    let typed_ok = typed.parse::<u8>().is_ok();
    println!("[{typed}] is a byte: {}", if typed_ok { "yes" } else { "no" });
    let padded_ok = padded.trim().parse::<u8>().is_ok();
    println!("[{padded}] is a byte: {}", if padded_ok { "yes" } else { "no" });
    let word_ok = word.parse::<u8>().is_ok();
    println!("[{word}] is a byte: {}", if word_ok { "yes" } else { "no" });
    let big_ok = big.parse::<u8>().is_ok();
    println!("[{big}] is a byte: {}", if big_ok { "yes" } else { "no" });
    // all asks the test of every character, like LINQ's All
    let digits = big.chars().all(is_digit);
    println!("[{big}] digits only: {}", if digits { "yes" } else { "no" });

    // Watch out: parse accepts no spaces, on either side
    assert!(padded.parse::<u8>().is_err());
    assert!("7 ".parse::<u8>().is_err());
    assert_eq!("+7".parse::<u8>(), Ok(7));
    // Watch out: the digits-only test says yes to an empty string
    assert!("".chars().all(is_digit));
    // Takeaway: a wider type takes 300
    assert_eq!(big.parse::<u16>(), Ok(300));
}
