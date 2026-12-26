// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.4.2
fn main() {
    let reading = ("rain", 4.5);
    let text = match reading {
        ("rain", millimeters) if millimeters > 0.0 => {
            format!("rain: {millimeters} mm")
        }
        ("rain", _) => String::from("rain: dry"),
        ("temperature", degrees) => format!("temperature: {degrees} degrees"),
        _ => String::from("unknown reading"),
    };
    println!("reading: {text}");

    // Takeaway: a dry gauge takes the second arm
    let dry = match ("rain", 0.0) {
        ("rain", millimeters) if millimeters > 0.0 => "wet",
        ("rain", _) => "dry",
        _ => "other",
    };
    assert_eq!(dry, "dry");
    gust();
    list_patterns();
}

// Code 8.4.4
fn gust() {
    let gust_reading = ("wind", Some(72.5));
    let gust_text = match gust_reading {
        ("wind", Some(gust)) if gust > 60.0 => {
            format!("gust of {gust} km/h, storm")
        }
        ("wind", Some(gust)) => format!("gust of {gust} km/h"),
        ("wind", None) => String::from("no gust recorded"),
        _ => String::from("unknown reading"),
    };
    println!("wind: {gust_text}");

    // Watch out: a misspelled tag compiles and never matches
    let typo = match ("rain", 4.5) {
        ("rian", _) => "rain",
        _ => "unknown",
    };
    assert_eq!(typo, "unknown");
}

// Code 8.4.6
fn list_patterns() {
    let readings: [i8; 4] = [12, 15, 9, 21];
    let [first, .., last] = readings;
    println!("first {first}, last {last}");
    match readings.as_slice() {
        [.., previous, latest] => {
            println!("last change: {previous} to {latest}");
        }
        _ => println!("last change: none"),
    }

    // Watch out: [start, .., end] needs two items
    assert_eq!(trend(&[]), "no readings");
    let rest_count = match readings.as_slice() {
        [_, rest @ ..] => rest.len(),
        [] => 0,
    };
    assert_eq!(rest_count, 3);
    trends();
}

// Code 8.4.8
fn trend(log: &[i8]) -> String {
    match log {
        [] => String::from("no readings"),
        [only] => format!("one reading, {only}"),
        [start, .., end] if end > start => {
            format!("warming, {start} to {end}")
        }
        [start, .., end] => format!("not warming, {start} to {end}"),
    }
}

fn trends() {
    let readings: [i8; 4] = [12, 15, 9, 21];
    let today: [i8; 1] = [17];
    println!("trend: {}", trend(&readings));
    println!("today: {}", trend(&today));
}
