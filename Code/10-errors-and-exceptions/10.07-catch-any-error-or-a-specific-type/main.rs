// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.7.2
use std::error::Error;
use std::num::{IntErrorKind, ParseIntError};

fn port_from_line(line: &str) -> Result<u16, Box<dyn Error>> {
    let (_, text) = line.split_once('=').ok_or("no '=' in the line")?;
    Ok(text.parse::<u16>()?)
}

fn describe(error: Box<dyn Error>) -> String {
    match error.downcast_ref::<ParseIntError>().map(ParseIntError::kind) {
        Some(IntErrorKind::PosOverflow) => String::from("too large for a port"),
        Some(_) => String::from("not a number"),
        None => error.to_string(),
    }
}

fn main() {
    let lines = ["port=8080", "port=three", "port=70000", "color"];
    for index in 0..lines.len() {
        match port_from_line(lines[index]) {
            Ok(port) => println!("    line {index}: port {port}"),
            Err(error) => println!("    line {index}: {}", describe(error)),
        }
    }

    // Watch out: a boxed text message is neither library type
    let text_error = port_from_line("color").unwrap_err();
    assert!(text_error.downcast_ref::<ParseIntError>().is_none());
    assert!(text_error.downcast_ref::<std::io::Error>().is_none());
    one_call();
}

// Code 10.7.4
use std::fs;
use std::io;

fn one_call() {
    match fs::read_to_string("settings.missing") {
        Ok(text) => println!("read {} bytes", text.len()),
        Err(error) => match error.kind() {
            io::ErrorKind::NotFound => println!("settings file not found"),
            _ => println!("settings file could not be read"),
        },
    }

    // Watch out: the io::Error message comes from the operating system
    if cfg!(windows) {
        let error = fs::read_to_string("settings.missing").unwrap_err();
        let expected = "The system cannot find the file specified. \
                        (os error 2)";
        assert_eq!(error.to_string(), expected);
    }
}
