// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.7.2
fn main() {
    let tracking_code = "PX-4821";
    let safe_place: Option<&str> = None;

    // unwrap_or gives a default for None, like ??
    let note = safe_place.unwrap_or("reception");
    println!("{tracking_code} safe place: {note}");

    // get_or_insert fills the Option in only while it is None, like ??=
    let mut attempts: Option<u8> = None;
    attempts.get_or_insert(1);
    attempts.get_or_insert(5);
    let count = attempts.unwrap_or(0);
    println!("attempts: {count}");

    // Takeaway: the default is used for None, and Some(1) stays
    assert_eq!(note, "reception");
    assert_eq!(attempts, Some(1));
    // Watch out: unwrap_or builds its default even when it is not used
    let mut built: u8 = 0;
    let door = Some("front door").unwrap_or({
        built += 1;
        "reception"
    });
    assert_eq!((door, built), ("front door", 1));

    reach_through();
}

// Code 4.7.4
fn local_number(phone: &str) -> Option<&str> {
    phone.strip_prefix("+351 ")
}

fn reach_through() {
    let phone: Option<&str> = Some("+351 912 345 678");
    let no_phone: Option<&str> = None;

    // map reaches through to the value, like ?.; unwrap_or finishes it
    let length = phone.map(str::len).unwrap_or(0);
    let missing_length = no_phone.map(str::len).unwrap_or(0);
    println!("phone length: {length}, missing: {missing_length}");

    // and_then, for a step that may itself give None
    let local_part = phone.and_then(local_number).unwrap_or("none");
    println!("local number: {local_part}");

    // Takeaway: map gives an Option<usize>, None passes through
    assert_eq!(phone.map(str::len), Some(16_usize));
    assert_eq!(no_phone.map(str::len), None);
    // Takeaway: and_then joins two missing cases into one
    assert_eq!(no_phone.and_then(local_number), None);
    assert_eq!(Some("912").and_then(local_number), None);
    // Watch out: map with a step that returns an Option nests it
    assert_eq!(phone.map(local_number), Some(Some("912 345 678")));
}
