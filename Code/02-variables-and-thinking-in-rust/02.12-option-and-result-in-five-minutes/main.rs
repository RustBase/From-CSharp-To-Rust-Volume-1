// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.12.2
fn main() {
    let gust: Option<u8> = Some(38);
    let calm: Option<u8> = None;

    // match takes the value out, and has to say what happens on None
    match gust {
        Some(speed) => println!("gust: {speed} km/h"),
        None => println!("gust: none"),
    }
    match calm {
        Some(speed) => println!("calm: {speed} km/h"),
        None => println!("calm: none"),
    }

    // unwrap_or gives a default for None, like ??
    let calm_or_zero = calm.unwrap_or(0);
    println!("calm or zero: {calm_or_zero}");

    // Takeaway: unwrap_or keeps a present value
    assert_eq!(gust.unwrap_or(0), 38);
    assert_eq!(calm_or_zero, 0);
    // Watch out: Some(0) is a value, not None
    let still: Option<u8> = Some(0);
    assert!(still.is_some());
    assert_eq!(still.unwrap_or(99), 0);

    results();
}

// Code 2.12.4
fn results() {
    let good = "21";
    let bad = "n/a";

    // parse returns Ok(number) or Err(reason); match handles both
    match good.parse::<i8>() {
        Ok(reading) => println!("reading: {reading}"),
        Err(_) => println!("could not read {good}"),
    }
    match bad.parse::<i8>() {
        Ok(reading) => println!("reading: {reading}"),
        Err(_) => println!("could not read {bad}"),
    }

    // unwrap_or gives a default for Err
    let reading_or_zero = bad.parse::<i8>().unwrap_or(0);
    println!("reading or zero: {reading_or_zero}");

    // Takeaway: the Err carries the reason
    assert_eq!(good.parse::<i8>(), Ok(21));
    match bad.parse::<i8>() {
        Ok(_) => panic!("expected an Err"),
        Err(error) => {
            assert_eq!(error.to_string(), "invalid digit found in string");
        }
    }
    // Watch out: parse does not trim spaces
    assert!(" 21".parse::<i8>().is_err());
    assert_eq!(" 21".trim().parse::<i8>(), Ok(21));
}
