// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.1.2
fn main() {
    let lines = ["port=8080", "retries=three"];
    for index in 0..lines.len() {
        let line = lines[index];
        let (name, text) = line.split_once('=').unwrap_or((line, ""));
        match text.parse::<u16>() {
            Ok(value) => println!("    line {index}: {name} = {value}"),
            Err(_) => println!("    line {index}: '{text}' is not a number"),
        }
        println!("    line {index}: done with {line}");
    }

    // Watch out: the error text is not .NET's
    let error = "three".parse::<u16>().unwrap_err();
    assert_eq!(error.to_string(), "invalid digit found in string");
    fallback();
}

// Code 10.1.4
fn fallback() {
    let retries = match "three".parse::<u8>() {
        Ok(value) => value,
        Err(_) => 3,
    };
    println!("retries, with fallback: {retries}");
}
