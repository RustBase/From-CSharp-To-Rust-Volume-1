// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.4.2
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(0) => Err(String::from("port 0 is not allowed")),
        Ok(port) => Ok(port),
        Err(_) => Err(format!("'{text}' is not a port")),
    }
}

fn main() {
    let inputs = ["8080", "three", "0"];
    for index in 0..inputs.len() {
        match parse_port(inputs[index]) {
            Ok(port) => println!("    input {index}: port {port}"),
            Err(message) => println!("    input {index}: rejected: {message}"),
        }
    }

    // Watch out: get asks instead of panicking
    let ports: [u16; 2] = [8080, 8081];
    assert_eq!(ports.get(5), None);
    assert_eq!(ports.get(1), Some(&8081));
    // Watch out: checked_add answers None instead of panicking
    assert_eq!(u16::MAX.checked_add(1), None);
    contract();
}

// Code 10.4.4
fn bind_address(port: u16) -> String {
    if port == 0 {
        panic!("bind_address got port 0; parse_port should reject it");
    }
    format!("0.0.0.0:{port}")
}

fn contract() {
    let port: u16 = 8080;
    println!("bind {}", bind_address(port));
}

// Code 10.4.5
// shown in the recipe; it panics if run
#[allow(dead_code)]
fn careless_port() {
    let text = "three";
    let port = text.parse::<u16>().unwrap();
    println!("port: {port}");
}
