// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.3.2
fn main() {
    let wind: i16 = 45;
    let force = match wind {
        ..20 => "calm",
        20..40 => "breezy",
        40..60 => "gale",
        _ => "storm",
    };
    println!("wind {wind} km/h: {force}");

    // Watch out: 60 is not in 40..60
    assert_eq!(force_of(60), "storm");
    assert_eq!(force_of(59), "gale");
    exposure();
    warning();
}

fn force_of(wind: i16) -> &'static str {
    match wind {
        ..20 => "calm",
        20..40 => "breezy",
        40..60 => "gale",
        _ => "storm",
    }
}

// Code 8.3.4
fn exposure() {
    let direction = 'N';
    let exposure = match direction {
        'N' | 'S' => "along the valley",
        'E' | 'W' => "across the valley",
        _ => "diagonal",
    };
    println!("wind from {direction}: {exposure}");
}

// Code 8.3.6
fn warning() {
    let temperature: i16 = 21;
    let wind: i16 = 45;
    let warning = match (temperature, wind) {
        (..=0, _) => String::from("frost"),
        (_, 60..) => String::from("storm"),
        (30.., _) => String::from("heat"),
        (degrees, speed @ 40..60) if speed > 2 * degrees => {
            format!("wind chill, {speed} km/h at {degrees} degrees")
        }
        _ => String::from("none"),
    };
    println!("warning: {warning}");

    // Watch out: no not pattern, so a guard takes the faulty values
    assert_eq!(check(-5), "faulty");
    assert_eq!(check(45), "ok");
}

fn check(wind: i16) -> &'static str {
    match wind {
        speed if speed < 0 || speed > 150 => "faulty",
        _ => "ok",
    }
}
