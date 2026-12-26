// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.12.2
fn main() {
    let raw = "17";
    let bad = "--";
    let gust: Option<u8> = Some(38);

    // if let tries the pattern Ok(t) and names t for the block
    if let Ok(t) = raw.parse::<i8>() {
        println!("reading: {t}");
    }
    if let Ok(t) = bad.parse::<i8>() {
        println!("reading: {t}");
    } else {
        println!("skipped: {bad}");
    }
    // Some(speed) plays the part of gust is byte speed
    if let Some(speed) = gust {
        println!("gust: {speed} km/h");
    }
    // a let chain adds a condition that already sees t
    if let Ok(t) = raw.parse::<i8>() && t > 15 {
        println!("warm: {t}");
    }

    early();
}

// Code 8.12.4
fn early() {
    let log = ["12", "--", "9"];
    let mut total: i16 = 0;

    for (index, entry) in log.iter().enumerate() {
        // let else binds reading for the rest of the body, or leaves
        let Ok(reading) = entry.parse::<i8>() else {
            println!("    entry {index}: skipped {entry}");
            continue;
        };
        println!("    entry {index}: added {reading}");
        total += i16::from(reading);
    }
    println!("total: {total}");
    let station = "WX-07";
    let Some((_, number)) = station.split_once('-') else {
        println!("no number in {station}");
        return;
    };
    println!("station number: {number}");

    // Watch out: with break, the first bad entry ends the loop
    let mut until_bad: i16 = 0;
    for entry in log {
        let Ok(reading) = entry.parse::<i8>() else {
            break;
        };
        until_bad += i16::from(reading);
    }
    assert_eq!((total, until_bad), (21, 12));
}
