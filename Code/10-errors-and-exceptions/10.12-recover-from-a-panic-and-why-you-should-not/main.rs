// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.12.2
use std::panic;

// an old helper that panics on bad input: the bug the net catches
fn retries_or_panic(line: &str) -> u32 {
    let (_, value) = line.split_once('=').expect("a line has '='");
    value.parse::<u32>().unwrap()
}

fn main() {
    let lines = ["retries=5", "retries=three"];
    // a hook that does nothing, so no panic message is printed
    panic::set_hook(Box::new(|_| {}));
    for (index, line) in lines.into_iter().enumerate() {
        // catch_unwind runs the closure and turns a panic into an Err
        match panic::catch_unwind(|| retries_or_panic(line)) {
            Ok(count) => println!("    line {index}: {count} retries"),
            Err(_) => println!("    line {index}: caught at the boundary"),
        }
    }
    // take_hook puts the default hook back
    let _ = panic::take_hook();

    checks();
    instead();
}

// Watch out: the payload is a String from unwrap, a &str from a literal
fn checks() {
    panic::set_hook(Box::new(|_| {}));
    let caught = panic::catch_unwind(|| retries_or_panic("retries=x"));
    let literal = panic::catch_unwind(|| -> u32 { panic!("no retries") });
    let mut attempts: u8 = 0;
    let counted = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        attempts += 1;
        retries_or_panic("retries=x")
    }));
    let _ = panic::take_hook();
    let payload = caught.unwrap_err();
    assert!(payload.downcast_ref::<String>().is_some());
    let payload = literal.unwrap_err();
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"no retries"));
    assert!(counted.is_err());
    assert_eq!(attempts, 1);
}

// Code 10.12.4
// the helper as it should be: a bad value is an ordinary Err
fn retries(line: &str) -> Result<u32, String> {
    let (_, value) = line.split_once('=').ok_or("no '='")?;
    value.parse::<u32>().map_err(|_| String::from("not a number"))
}

fn instead() {
    let settings = ["retries=5", "retries=three"];
    for (index, line) in settings.into_iter().enumerate() {
        match retries(line) {
            Ok(count) => println!("    line {index}: {count} retries"),
            Err(_) => println!("    line {index}: not a number, using 3"),
        }
    }
}

// Code 10.12.5
#[allow(dead_code)] // not shown
fn without_hook() {
    let line = "retries=three";
    // no set_hook: the default hook prints the message to stderr first
    let caught = std::panic::catch_unwind(|| {
        let (_, value) = line.split_once('=').unwrap();
        value.parse::<u32>().unwrap()
    });
    println!("caught: {}", caught.is_err());
}
