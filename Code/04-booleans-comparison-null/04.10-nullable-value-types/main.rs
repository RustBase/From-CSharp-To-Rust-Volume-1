// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.10.2
fn main() {
    let attempts: Option<u8> = Some(2);
    let untried: Option<u8> = None;

    // is_some and is_none say whether there is a number
    if attempts.is_some() {
        println!("PX-4821 attempts recorded: yes");
    }
    if untried.is_none() {
        println!("untried attempts recorded: no");
    }

    // unwrap_or_default gives the number, or the type's default, 0
    let so_far = attempts.unwrap_or_default();
    let untried_so_far = untried.unwrap_or_default();
    println!("attempts so far: {so_far}, untried: {untried_so_far}");

    // Takeaway: unwrap_or(1) is GetValueOrDefault(1)
    assert_eq!(untried.unwrap_or(1), 1);
    // Takeaway: the same Option serves text
    let safe_place: Option<&str> = None;
    assert!(safe_place.is_none());
    assert_eq!(safe_place.unwrap_or_default(), "");
    // Watch out: None sorts before every Some; == compares with Some(...)
    assert!(untried < Some(3));
    assert!(attempts == Some(2));
    assert!(attempts > Some(1));
    // Watch out: the default hides the difference between none and zero
    let none_yet: Option<u8> = Some(0);
    assert_eq!(none_yet.unwrap_or_default(), untried.unwrap_or_default());
    assert!(none_yet.is_some());

    arithmetic();
}

// Code 4.10.4
fn add_one(count: u8) -> u8 {
    count + 1
}

fn arithmetic() {
    let recorded: Option<u8> = Some(2);
    let fresh: Option<u8> = None;

    // map runs add_one on a number and passes None through
    let next = recorded.map(add_one);
    let fresh_next = fresh.map(add_one);
    match next {
        Some(count) => println!("next attempt: {count}"),
        None => println!("next attempt: unknown"),
    }
    if fresh_next.is_none() {
        println!("fresh parcel next attempt: unknown");
    }
    // take the number out first to count from zero
    let first_attempt = fresh.unwrap_or_default() + 1;
    println!("fresh parcel, counting from zero: {first_attempt}");

    // Takeaway: Some(3) and None
    assert_eq!((next, fresh_next), (Some(3), None));
}
