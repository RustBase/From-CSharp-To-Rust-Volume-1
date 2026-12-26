// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.8.2
fn main() {
    let location = "東京本社 3階";

    // a byte range at an offset that find returned
    match location.find(' ') {
        Some(space) => {
            println!("office: {}", &location[..space]);
            println!("floor: {}", &location[space + 1..]);
        }
        None => println!("office: {location}"),
    }
    // get returns None when a range ends inside a character
    let city = location.get(0..6).unwrap_or("?");
    println!("city: {city}");
    // count characters: skip 1, take 3, gather them into a String
    let middle: String = location.chars().skip(1).take(3).collect();
    println!("characters 1 to 3: [{middle}]");

    // Takeaway: find counts bytes, 4 kanji of 3 bytes each
    assert_eq!(location.find(' '), Some(12));
    // Watch out: a byte range is not a character range
    assert_eq!(&location[0..6], "東京");
    // Watch out: byte 2 is inside 東, so &location[0..2] would panic
    assert!(!location.is_char_boundary(2));
    assert_eq!(location.get(0..2), None);
    assert_eq!(location.get(0..40), None);
}
