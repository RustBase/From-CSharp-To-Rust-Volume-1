// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.3.2
use std::error::Error;

fn read_port(line: &str) -> Result<u16, Box<dyn Error>> {
    let (_, text) = line.split_once('=').ok_or("no '=' in the line")?;
    let port = text.parse::<u16>()?;
    Ok(port)
}

fn start_server(line: &str) -> Result<String, Box<dyn Error>> {
    let port = read_port(line)?;
    Ok(format!("listening on {port}"))
}

fn main() {
    let lines = ["port=8080", "port=70000", "color"];
    for index in 0..lines.len() {
        match start_server(lines[index]) {
            Ok(status) => println!("    line {index}: {status}"),
            Err(_) => println!("    line {index}: server not started"),
        }
    }

    // Watch out: ? passes the ParseIntError on unchanged
    use std::num::{IntErrorKind, ParseIntError};
    let error = start_server("port=70000").unwrap_err();
    let parse_error = error.downcast_ref::<ParseIntError>().unwrap();
    assert_eq!(*parse_error.kind(), IntErrorKind::PosOverflow);
    assert_eq!(error.to_string(), "number too large to fit in target type");
    // Watch out: too large and not a number are one type
    let not_number = "three".parse::<u16>().unwrap_err();
    assert_eq!(*not_number.kind(), IntErrorKind::InvalidDigit);
    own_words();
}

// Code 10.3.4
fn read_port_with_message(line: &str) -> Result<u16, String> {
    let (_, text) = line.split_once('=').ok_or("no '=' in the line")?;
    let port = text
        .parse::<u16>()
        .map_err(|_| format!("'{text}' is not a port"))?;
    Ok(port)
}

fn own_words() {
    let lines = ["port=8080", "port=70000", "color"];
    for index in 0..lines.len() {
        match read_port_with_message(lines[index]) {
            Ok(port) => println!("    line {index}: port {port}"),
            Err(message) => println!("    line {index}: {message}"),
        }
    }
}
