// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.13.2
use std::error::Error;

// main returns a Result: Ok(()) for success, or any error in a box
fn main() -> Result<(), Box<dyn Error>> {
    let latte: u32 = 340;
    let text = "3";
    // ? hands a parse error back from main (section 10.3)
    let quantity: u32 = text.parse()?;
    println!("{quantity} lattes: {} cents", quantity * latte);
    checks(); // not shown
    let _ = till(); // not shown
    Ok(())
}

// Code 9.13.4
use std::num::ParseIntError;
use std::process::ExitCode;

fn order_total(text: &str) -> Result<u32, ParseIntError> {
    let latte: u32 = 340;
    // map runs the closure on the number inside Ok, as in section 9.8
    text.trim().parse::<u32>().map(|quantity| quantity * latte)
}

// main returns ExitCode, and picks the message and the code itself
fn till() -> ExitCode {
    match order_total(" 3 ") {
        Ok(total) => {
            println!("order total: {total} cents");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("cannot take the order: {error}");
            ExitCode::from(2)
        }
    }
}

// Watch out: the two forms of the same error
fn checks() {
    let error = order_total("three").unwrap_err();
    assert_eq!(error.to_string(), "invalid digit found in string");
    assert_eq!(format!("{error:?}"), "ParseIntError { kind: InvalidDigit }");
}
