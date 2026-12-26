// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.5.2
const DEFAULT_PORT: &str = "8080";
const DEFAULT_TIMEOUT: &str = "30";

fn scheme_port(scheme: &str) -> u16 {
    match scheme {
        "http" => 80,
        "https" => 443,
        other => panic!("unknown scheme '{other}' in the built-in table"),
    }
}

fn main() {
    let port = DEFAULT_PORT
        .parse::<u16>()
        .expect("the default port is a valid u16");
    println!("default port: {port}");
    let timeout = DEFAULT_TIMEOUT.parse::<u8>().unwrap();
    println!("default timeout: {timeout}");
    let https = scheme_port("https");
    println!("https port: {https}");

    // Watch out: unwrap reports the error but not the assumption
    let unwrap_text = panic_message(|| {
        "80800".parse::<u16>().unwrap();
    });
    let expected = "called `Result::unwrap()` on an `Err` value: \
                    ParseIntError { kind: PosOverflow }";
    assert_eq!(unwrap_text, expected);
    let expect_text = panic_message(|| {
        "80800".parse::<u16>().expect("the default port is a valid u16");
    });
    assert!(expect_text.starts_with("the default port is a valid u16: "));
    let table_text = panic_message(|| {
        scheme_port("ftp");
    });
    assert_eq!(table_text, "unknown scheme 'ftp' in the built-in table");
}

// Code 10.5.3
// shown in the recipe; it panics if run
#[allow(dead_code)]
fn bet_loses() {
    let default_port = "80800";
    let port = default_port
        .parse::<u16>()
        .expect("the default port is a valid u16");
    println!("default port: {port}");
}

// Check: run a function that panics, silence the report, return the message
fn panic_message(work: fn()) -> String {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(work);
    std::panic::set_hook(hook);
    let payload = result.unwrap_err();
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    payload.downcast_ref::<&str>().unwrap().to_string()
}
