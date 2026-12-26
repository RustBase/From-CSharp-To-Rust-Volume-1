// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.8.2
use std::any::type_name_of_val;
use std::cell::Cell;

fn main() {
    let readings: u8;
    // assigned before it is read: the compiler checks it
    readings = 4;
    {
        let city = String::from("Lisbon");
        println!("{city}: {readings} readings");
        // city goes out of scope at the brace below, and its text is freed
    }

    assert_eq!(readings, 4);
    check_scope_end();
    inferred_later();
}

// Takeaway: a value is freed at the closing brace of its owner's block
fn check_scope_end() {
    struct Tracked<'a>(&'a Cell<bool>);
    impl Drop for Tracked<'_> {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let freed = Cell::new(false);
    {
        let _tracked = Tracked(&freed);
        assert!(!freed.get());
    }
    assert!(freed.get());
}

// Code 2.8.4
const MAX_READINGS: u8 = 24;

fn inferred_later() {
    // an integer of some kind; the next line makes it a u8
    let readings = 4;
    let left = MAX_READINGS - readings;
    println!("Lisbon: {readings} readings, {left} left today");

    // Takeaway: the later line decided the type
    assert_eq!(type_name_of_val(&readings), "u8");
    assert_eq!(type_name_of_val(&left), "u8");
    // Watch out: a whole number becomes a decimal only when written out
    let average = readings as f64;
    assert_eq!(average, 4.0);
}
