// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.8.2
use std::num::IntErrorKind;

// a guard on an Err arm does the work of a when filter on a catch
fn describe_port(value: &str) -> String {
    match value.parse::<u16>() {
        Ok(port) => format!("port {port}"),
        Err(error) if *error.kind() == IntErrorKind::Empty => {
            String::from("empty, default port 8080")
        }
        Err(error) if *error.kind() == IntErrorKind::PosOverflow => {
            String::from("too large for a port")
        }
        Err(_) => String::from("not a number"),
    }
}

fn main() {
    let values = ["8080", "", "three", "70000"];
    // enumerate() numbers the values from 0
    for (index, value) in values.into_iter().enumerate() {
        println!("    port {index} '{value}': {}", describe_port(value));
    }

    // Watch out: inspect_err runs on an Err and hands the Result back
    let mut logged: u8 = 0;
    let result = "three".parse::<u16>().inspect_err(|_| logged += 1);
    assert!(result.is_err());
    assert_eq!(logged, 1);

    settings();
}

// Code 10.8.4
use std::io::ErrorKind::NotFound;

fn load_settings(path: &str, allow_defaults: bool) -> String {
    match std::fs::read_to_string(path) {
        Ok(text) => format!("read {} lines", text.lines().count()),
        // the guard reads the error and a variable, like when (...)
        Err(error) if error.kind() == NotFound && allow_defaults => {
            String::from("not found, using defaults")
        }
        Err(_) => String::from("cannot be read"),
    }
}

fn settings() {
    let path = "settings.missing";
    println!("{path}: {}", load_settings(path, true));

    // Takeaway: with allow_defaults false, the guard fails
    assert_eq!(load_settings(path, false), "cannot be read");
}
