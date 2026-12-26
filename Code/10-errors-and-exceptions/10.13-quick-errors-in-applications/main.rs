// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.13.2
use anyhow::{Context, Result, anyhow, bail};

fn parse_port(line: &str) -> Result<u16> {
    let (name, value) = line
        .split_once('=')
        .ok_or_else(|| anyhow!("no '=' in '{line}'"))?;
    if name != "port" {
        // bail! returns that error at once, like throw
        bail!("expected port, found '{name}'");
    }
    let port = value
        .parse::<u16>()
        .with_context(|| format!("bad port value '{value}'"))?;
    Ok(port)
}

fn main() {
    let lines = ["port=8080", "port=three", "color", "timeout=30"];
    for (index, line) in lines.into_iter().enumerate() {
        match parse_port(line) {
            Ok(port) => println!("    line {index}: port {port}"),
            Err(error) => println!("    line {index}: {error}"),
        }
    }

    // Watch out: {} shows the outer message, {:#} the whole chain
    let error = parse_port("port=three").unwrap_err();
    assert_eq!(format!("{error}"), "bad port value 'three'");
    assert_eq!(
        format!("{error:#}"),
        "bad port value 'three': invalid digit found in string"
    );

    chains();
}

// Code 10.13.4
use std::io::ErrorKind::NotFound;

fn startup(line: &str) -> Result<u16> {
    parse_port(line).context("startup failed")
}

fn load_port(path: &str) -> Result<u16> {
    let text = std::fs::read_to_string(path)
        .context("could not read the settings file")?;
    parse_port(text.trim())
}

fn chains() {
    // {:#} prints every message in the chain, outside in
    if let Err(error) = startup("color") {
        println!("report: {error:#}");
    }
    if let Err(error) = load_port("settings.missing") {
        // downcast_ref finds the io::Error inside the chain
        let io_error = error.downcast_ref::<std::io::Error>();
        if io_error.is_some_and(|cause| cause.kind() == NotFound) {
            println!("settings.missing: {error} (file not found)");
        }
    }
}
