// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.2.2
fn parse_setting(line: &str) -> Result<(&str, u16), String> {
    let Some((name, text)) = line.split_once('=') else {
        return Err(format!("no '=' in '{line}'"));
    };
    match text.parse::<u16>() {
        Ok(value) => Ok((name, value)),
        Err(_) => Err(format!("'{text}' is not a number for {name}")),
    }
}

fn main() {
    let lines = ["timeout=30", "color", "retries=three"];
    for index in 0..lines.len() {
        match parse_setting(lines[index]) {
            Ok((name, value)) => println!("    line {index}: {name} = {value}"),
            Err(message) => println!("    line {index}: rejected: {message}"),
        }
    }

    // Watch out: a String error holds only the text we put in
    assert_eq!(parse_setting("color"), Err(String::from("no '=' in 'color'")));
}
