// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.10.2
fn main() {
    let cadence_text = "87";
    let battery_text = " 73";
    let speed_text = "28.13";
    let lowest_text = "-12";

    // ::<u8> names the type that parse produces
    let cadence = cadence_text.parse::<u8>().unwrap_or(0);
    // parse takes no spaces, so trim them first
    let battery = battery_text.trim().parse::<u8>().unwrap_or(0);
    println!("cadence: {cadence} rpm, battery: {battery}%");

    // the same parse reads a float and a signed number
    let speed = speed_text.parse::<f64>().unwrap_or(0.0);
    let lowest_point = lowest_text.parse::<i16>().unwrap_or(0);
    println!("speed: {speed} km/h, lowest point: {lowest_point} m");

    // Takeaway: Ok(87); a typed variable names the type instead
    assert_eq!(cadence_text.parse::<u8>(), Ok(87));
    let typed: u8 = cadence_text.parse().unwrap_or(0);
    assert_eq!(typed, 87);
    // Takeaway: without trim, " 73" is an Err
    assert!(battery_text.parse::<u8>().is_err());
    assert_eq!(battery, 73);
    assert_eq!((speed, lowest_point), (28.13, -12));

    reasons();
}

// Code 3.10.4
use std::num::IntErrorKind;

fn reasons() {
    let heart_rate_text = "300";
    let typed_text = "8x";

    // kind() says why parse failed, as the exception type does in C#
    match heart_rate_text.parse::<u8>() {
        Ok(heart_rate) => println!("heart rate: {heart_rate} bpm"),
        Err(error) => {
            if error.kind() == &IntErrorKind::PosOverflow {
                println!("{heart_rate_text}: too large for the type");
            }
        }
    }
    match typed_text.parse::<u8>() {
        Ok(heart_rate) => println!("heart rate: {heart_rate} bpm"),
        Err(error) => {
            if error.kind() == &IntErrorKind::InvalidDigit {
                println!("{typed_text}: not a number");
            }
        }
    }

    // Takeaway: the error describes itself
    match heart_rate_text.parse::<u8>() {
        Ok(_) => panic!("expected an Err"),
        Err(error) => {
            let text = error.to_string();
            assert_eq!(text, "number too large to fit in target type");
        }
    }
    // Watch out: a minus sign on an unsigned type is an invalid digit
    match "-12".parse::<u32>() {
        Ok(_) => panic!("expected an Err"),
        Err(error) => assert_eq!(error.kind(), &IntErrorKind::InvalidDigit),
    }
    // Watch out: no culture: no decimal comma, no thousands separator
    assert!("28,13".parse::<f64>().is_err());
    assert!("42,195".parse::<u32>().is_err());
    // Watch out: what counts as a float differs
    assert!("inf".parse::<f64>().unwrap_or(0.0).is_infinite());
    assert!("Infinity".parse::<f64>().unwrap_or(0.0).is_infinite());
    assert_eq!("1e3".parse::<f64>(), Ok(1000.0));
    assert!("87.0".parse::<u8>().is_err());
    // Watch out: with no type named, the 0 makes parse produce an i32
    let quiet = heart_rate_text.parse().unwrap_or(0);
    assert_eq!(std::any::type_name_of_val(&quiet), "i32");
}
