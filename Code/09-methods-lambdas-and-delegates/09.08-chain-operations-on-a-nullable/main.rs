// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.8.2
fn main() {
    let card: Option<&str> = Some("  LOY-10 ");
    let no_card: Option<&str> = None;

    // map runs a step on the value inside Some; None passes through
    let code = card.map(str::trim);
    println!("card code: {}", code.unwrap_or("none"));
    let no_code = no_card.map(str::trim);
    println!("no card code: {}", no_code.unwrap_or("none"));

    // and_then runs a step that may itself give None
    let digits = card
        .map(str::trim)
        .and_then(|code| code.strip_prefix("LOY-"))
        .and_then(|rest| rest.parse::<u8>().ok());
    println!("card digits: {}", digits.unwrap_or(0));

    // Watch out: map with a step that gives an Option nests them
    let nested = card.map(str::trim).map(|code| code.strip_prefix("LOY-"));
    assert_eq!(nested, Some(Some("10")));
    // Watch out: unwrap_or builds its default even when it is not used
    let mut built: u8 = 0;
    let mut build = || {
        built += 1;
        "none"
    };
    let _ = card.unwrap_or(build());
    assert_eq!(built, 1);

    discounts();
}

// Code 9.8.4
fn card_percent(card: Option<&str>) -> Option<u8> {
    card.map(str::trim)
        .and_then(|code| code.strip_prefix("LOY-"))
        .and_then(|rest| rest.parse::<u8>().ok())
        // filter turns a value that fails the test into None
        .filter(|percent| *percent <= 50)
}

fn discounts() {
    let latte: u32 = 340;
    let cards = [
        ("Mary", Some("  LOY-10 ")),
        ("John Smith", None),
        ("typed", Some("LOY-75")),
    ];
    // enumerate() numbers the cards from 0
    for (index, (name, scanned)) in cards.into_iter().enumerate() {
        let percent = u32::from(card_percent(scanned).unwrap_or(0));
        let price = latte - latte * percent / 100;
        println!("    card {index} ({name}): {percent}% off, latte {price}");
    }
}
