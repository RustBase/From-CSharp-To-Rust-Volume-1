// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.9.2
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

fn write_and_count(path: &Path) -> io::Result<usize> {
    {
        let mut file = File::create(path)?;
        file.write_all(b"port=8080\n")?;
        file.write_all(b"retries=three\n")?;
        // file is dropped and closed at this brace, on every path out
    }
    let text = fs::read_to_string(path)?;
    Ok(text.lines().count())
}

fn main() {
    let path = std::env::temp_dir().join("torust-10-09.txt");
    match write_and_count(&path) {
        Ok(count) => println!("settings file has {count} lines"),
        Err(_) => println!("settings file not written"),
    }

    cleanup();
}

// Code 10.9.4
use std::error::Error;

fn read_retries(path: &std::path::Path) -> Result<u32, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)?;
    let (_, value) = text.split_once("retries=").ok_or("no retries")?;
    Ok(value.trim().parse::<u32>()?)
}

fn cleanup() {
    let settings = std::env::temp_dir().join("torust-10-09.txt");
    match read_retries(&settings) {
        Ok(retries) => println!("retries: {retries}"),
        Err(_) => println!("retries: not a number"),
    }
    // the line after the match is the finally: a failure is a return
    if std::fs::remove_file(&settings).is_ok() {
        println!("settings file removed");
    }

    // Watch out: removing a file that is not there is an Err
    let again = std::fs::remove_file(&settings).unwrap_err();
    assert_eq!(again.kind(), io::ErrorKind::NotFound);
}
