// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 6.11.2
use fixed_decimal::Decimal;
use icu::decimal::DecimalFormatter;
use icu::locale::locale;

fn main() {
    // 1234567.891 as digits, the point moved left, rounded like N2
    let mut turnover = Decimal::from(1234567891);
    turnover.multiply_pow10(-3);
    turnover.round(-2);
    let mut total = Decimal::from(189);
    total.round(-2);

    let german =
        DecimalFormatter::try_new(locale!("de-DE").into(), Default::default());
    let german = german.unwrap();
    let american =
        DecimalFormatter::try_new(locale!("en-US").into(), Default::default());
    let american = american.unwrap();
    println!("de-DE N2: {}", german.format(&turnover));
    println!("en-US N2: {}", american.format(&turnover));
    println!("de-DE total: {}", german.format(&total));
    // the currency symbol goes where each culture puts it
    println!("de-DE C: {} €", german.format(&turnover));
    println!("en-US C: ${}", american.format(&turnover));

    // Takeaway: the separators are the plain ASCII . and ,
    let german_text = german.format_to_string(&turnover);
    assert_eq!(german_text.as_bytes(), b"1.234.567,89");
    assert_eq!(german.format_to_string(&Decimal::from(-1000)), "-1.000");
    // Takeaway: without round(-2) there are no decimals to show
    assert_eq!(german.format_to_string(&Decimal::from(189)), "189");
    // Takeaway: format! itself never looks at a culture
    assert_eq!(format!("{:.2}", 1234567.891), "1234567.89");
    // Watch out: the formatted value ignores width; a String does not
    assert_eq!(format!("{:>14}", german.format(&turnover)), "1.234.567,89");
    assert_eq!(format!("{:>14}", german_text), "  1.234.567,89");
    // Watch out: round sends a tie to the even neighbor
    let mut tie = Decimal::from(125);
    tie.multiply_pow10(-3);
    tie.round(-2);
    assert_eq!(tie.to_string(), "0.12");
}
