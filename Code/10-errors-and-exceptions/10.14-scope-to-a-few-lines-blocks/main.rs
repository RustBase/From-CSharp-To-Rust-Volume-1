// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.14.2
use std::error::Error;

fn main() {
    let pairs = [("9090", "45"), ("9090", "forty"), ("70000", "45")];
    for (index, (port_text, timeout_text)) in pairs.into_iter().enumerate() {
        // a closure called at once: each ? leaves only the closure
        let config = (|| -> Result<(u16, u32), Box<dyn Error>> {
            let port = port_text.parse::<u16>()?;
            let timeout = timeout_text.parse::<u32>()?;
            Ok((port, timeout))
        })();
        let (port, timeout) = config.unwrap_or((8080, 30));
        println!(
            "    pair {index} ({port_text}, {timeout_text}): \
             port {port}, timeout {timeout}"
        );
    }

    // Watch out: return inside the closure ends only the closure
    let early = (|| -> u8 {
        return 1;
    })();
    assert_eq!(early, 1);

    named();
}

// Code 10.14.4
fn parse_config(port: &str, timeout: &str)
    -> Result<(u16, u32), Box<dyn std::error::Error>> {
    Ok((port.parse::<u16>()?, timeout.parse::<u32>()?))
}

fn named() {
    let (port, timeout) = parse_config("9090", "forty").unwrap_or((8080, 30));
    println!("named: port {port}, timeout {timeout}");
    let (port, timeout) = parse_config("9090", "45").unwrap_or((8080, 30));
    println!("named: port {port}, timeout {timeout}");
}
