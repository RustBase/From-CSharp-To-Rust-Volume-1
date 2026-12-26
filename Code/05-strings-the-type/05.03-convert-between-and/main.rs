// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.3.2
fn main() {
    // from &str to String: each of the three copies the text
    let attendee: String = String::from("Mary");
    let city: String = "東京".to_string();
    let event_name: String = "Rust Meetup".to_owned();
    println!("attendee: {attendee}, city: {city}");
    println!("event: {event_name}");

    let mut badge: String = attendee.clone();
    badge.push_str(" from ");
    // &city is a &String, accepted where a &str is wanted
    badge.push_str(&city);
    // from String to &str: a view, no copy
    let view: &str = &badge;
    let same_view: &str = badge.as_str();
    println!("view: {view}");
    println!("same view: {same_view}");
    // back to a String: a second copy
    let copy: String = view.to_string();
    println!("copy: {copy}");

    // Takeaway: the views share the String's bytes, the copy does not
    assert_eq!(view.as_ptr(), badge.as_ptr());
    assert_eq!(same_view.as_ptr(), badge.as_ptr());
    assert_ne!(copy.as_ptr(), badge.as_ptr());
    // Takeaway: a String compares with a &str directly
    assert!(badge == "Mary from 東京");
    // Watch out: + takes a String on the left and a &str on the right
    let line = attendee + " from " + &city;
    assert_eq!(line, copy);
}
