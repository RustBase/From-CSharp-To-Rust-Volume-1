// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.10.2
// Some(port) where C# returns true, None where it returns false
fn try_port(text: &str) -> Option<u16> {
    // ok() turns the Result into an Option, and ? returns None early
    let port = text.parse::<u16>().ok()?;
    if port == 0 {
        return None;
    }
    Some(port)
}

fn main() {
    let ports = ["8080", "x", "0"];
    // enumerate() numbers the inputs from 0
    for (index, text) in ports.into_iter().enumerate() {
        if let Some(port) = try_port(text) {
            println!("    input {index} '{text}': port {port}");
        } else {
            println!("    input {index} '{text}': not a port");
        }
    }

    // Takeaway: several out parameters become a tuple in the Option
    assert_eq!(try_setting("timeout=30"), Some(("timeout", 30)));
    assert_eq!(try_setting("color"), None);
    // Watch out: unwrap_or(0) asks for C#'s default on purpose
    assert_eq!(try_port("x").unwrap_or(0), 0);

    reasons();
}

fn try_setting(line: &str) -> Option<(&str, u32)> {
    let (name, value) = line.split_once('=')?;
    Some((name, value.parse::<u32>().ok()?))
}

// Code 10.10.4
fn parse_port(text: &str) -> Result<u16, String> {
    // map_err swaps the ParseIntError for a message of our own
    let port = text
        .parse::<u16>()
        .map_err(|_| format!("'{text}' is not a number"))?;
    if port == 0 {
        return Err(String::from("port 0 is reserved"));
    }
    Ok(port)
}

fn reasons() {
    let inputs = ["8080", "x", "0"];
    for (index, text) in inputs.into_iter().enumerate() {
        match parse_port(text) {
            Ok(port) => println!("    input {index} '{text}': port {port}"),
            Err(reason) => println!("    input {index} '{text}': {reason}"),
        }
    }

    // Takeaway: the two shapes convert into each other in one call
    assert_eq!(parse_port("0").ok(), try_port("0"));
    assert!(try_port("x").ok_or("not a port").is_err());
}
