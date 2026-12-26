// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.5.2
fn main() {
    let mut readings = 4;
    let mut humidity: u8 = 63;
    let mut temperature = 21.5;
    humidity -= 5;
    temperature += 1.5;
    readings += 1;
    println!("{readings} readings, humidity {humidity}%, {temperature} C");
    // the old value first, then the increment
    let previous = readings;
    readings += 1;
    println!("previous count: {previous}, now: {readings}");

    // Takeaway 1: the compound operators gave 58 and 23
    assert_eq!((humidity, temperature), (58, 23.0));
    // Takeaway 3: previous kept the old value
    assert_eq!((previous, readings), (5, 6));

    // Watch out: integer /= drops the fraction, as in C#
    humidity /= 2;
    assert_eq!(humidity, 29);

    // Watch out: overflow panics in a debug build and wraps in a release build
    let full = u8::MAX;
    assert_eq!(full.checked_add(1), None);
    assert_eq!(full.wrapping_add(1), 0);
}
