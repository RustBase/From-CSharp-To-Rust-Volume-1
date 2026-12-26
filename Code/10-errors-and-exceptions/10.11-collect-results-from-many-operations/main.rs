// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.11.2
// an Err with a message for each way a line can be broken
fn parse_setting(line: &str) -> Result<(&str, u32), String> {
    let (name, value) = line
        .split_once('=')
        .ok_or_else(|| format!("no '=' in '{line}'"))?;
    let value = value
        .parse::<u32>()
        .map_err(|_| format!("bad number in '{line}'"))?;
    Ok((name, value))
}

fn main() {
    if let Ok((name, value)) = parse_setting("port=8080") {
        println!("parsed: {name} = {value}");
    }

    strict();
    lenient();
}

// Code 10.11.4
// ? inside the loop returns the first Err from the whole function
fn load_all(lines: &[&str]) -> Result<u8, String> {
    let mut loaded: u8 = 0;
    for (index, line) in lines.iter().enumerate() {
        let (name, value) = parse_setting(line)?;
        println!("    line {index} loaded: {name} = {value}");
        loaded += 1;
    }
    Ok(loaded)
}

fn strict() {
    let lines = [
        "port=8080", "timeout=30", "retries=three", "color", "retries=5",
    ];
    match load_all(&lines) {
        Ok(loaded) => println!("all {loaded} loaded"),
        Err(reason) => println!("stopped: {reason}"),
    }

    // Watch out: collect can do the whole of load_all in one line
    let all: Result<Vec<(&str, u32)>, String> =
        lines.iter().map(|line| parse_setting(line)).collect();
    assert_eq!(all, Err(String::from("bad number in 'retries=three'")));
}

// Code 10.11.6
fn load_each(lines: &[&str]) -> (u8, u8) {
    let mut loaded: u8 = 0;
    let mut skipped: u8 = 0;
    for (index, line) in lines.iter().enumerate() {
        match parse_setting(line) {
            Ok((name, value)) => {
                println!("    line {index} loaded: {name} = {value}");
                loaded += 1;
            }
            Err(reason) => {
                println!("    line {index} skipped: {reason}");
                skipped += 1;
            }
        }
    }
    (loaded, skipped)
}

fn lenient() {
    let lines = [
        "port=8080", "timeout=30", "retries=three", "color", "retries=5",
    ];
    let (loaded, skipped) = load_each(&lines);
    println!("{loaded} loaded, {skipped} skipped");
}
