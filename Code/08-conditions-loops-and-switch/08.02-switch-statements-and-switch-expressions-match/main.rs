// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.2.2
fn main() {
    let kind = "rain";
    let unit = match kind {
        "rain" => "mm",
        "wind" => "km/h",
        "temp" => "degrees C",
        _ => "unknown",
    };
    println!("{kind} is measured in {unit}");

    // Takeaway: an unexpected kind takes the _ arm
    let hail = match "hail" {
        "rain" => "mm",
        _ => "unknown",
    };
    assert_eq!(hail, "unknown");
    instrument();
}

// Code 8.2.4
fn instrument() {
    let kind = "rain";
    match kind {
        "rain" | "snow" => {
            println!("check the rain gauge");
            println!("empty it after reading");
        }
        "wind" => println!("check the anemometer"),
        _ => println!("no instrument to check"),
    }
}
