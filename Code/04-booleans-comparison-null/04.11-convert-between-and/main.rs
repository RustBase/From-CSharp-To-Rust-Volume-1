// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.11.2
fn main() {
    let phone: Option<&str> = Some("+351 912 345 678");
    let no_phone: Option<&str> = None;

    // ok_or turns a missing value into an Err that carries a reason
    let sms_phone: Result<&str, &str> = phone.ok_or("no phone");
    let no_sms_phone: Result<&str, &str> = no_phone.ok_or("no phone");
    match sms_phone {
        Ok(number) => println!("send SMS to {number}"),
        Err(reason) => println!("cannot send SMS: {reason}"),
    }
    match no_sms_phone {
        Ok(number) => println!("send SMS to {number}"),
        Err(reason) => println!("cannot send SMS: {reason}"),
    }

    // Takeaway: Some becomes Ok, None becomes Err
    assert_eq!(sms_phone, Ok("+351 912 345 678"));
    assert_eq!(no_sms_phone, Err("no phone"));
    // Watch out: ok_or_else calls its function only for None
    assert_eq!(no_phone.ok_or_else(missing_reason), Err("no phone"));
    assert_eq!(phone.ok_or_else(missing_reason), Ok("+351 912 345 678"));

    weights();
}

fn missing_reason() -> &'static str {
    "no phone"
}

// Code 4.11.4
fn weights() {
    let weight_text = "2.4";
    let bad_weight_text = "heavy";

    // ok() keeps the Ok value as Some and drops the reason of an Err
    let weight: Option<f64> = weight_text.parse::<f64>().ok();
    let bad_weight: Option<f64> = bad_weight_text.parse::<f64>().ok();
    match weight {
        Some(kilograms) => println!("weight: {kilograms} kg"),
        None => println!("weight {weight_text}: unknown"),
    }
    match bad_weight {
        Some(kilograms) => println!("weight: {kilograms} kg"),
        None => println!("weight {bad_weight_text}: unknown"),
    }

    // Takeaway: Ok(2.4) becomes Some(2.4), the Err becomes None
    assert_eq!(weight, Some(2.4));
    // Watch out: ok() throws the reason away
    match bad_weight_text.parse::<f64>() {
        Ok(_) => panic!("expected an Err"),
        Err(error) => assert_eq!(error.to_string(), "invalid float literal"),
    }
}
