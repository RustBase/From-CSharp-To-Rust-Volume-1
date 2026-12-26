// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.12.2
use num_bigint::BigUint;

fn main() {
    let gears: u8 = 22;
    // BigUint comes from the num-bigint crate and grows as needed
    let sequences = BigUint::from(gears).pow(30);
    let bits = sequences.bits();
    println!("gear sequences over 30 shifts: {sequences}");
    println!("bits needed: {bits}");

    // the usual operators, on borrowed values so sequences stays usable
    let one_more_shift = &sequences * gears;
    let either = &sequences + &one_more_shift;
    println!("over 31 shifts: {one_more_shift}");
    println!("over 30 or 31 shifts: {either}");

    // try_from gives an Err when the value does not fit
    let fits = if u128::try_from(&sequences).is_ok() { "yes" } else { "no" };
    println!("fits in 128 bits: {fits}");

    // Takeaway: 41 digits, 134 bits
    assert_eq!(sequences.to_string().len(), 41);
    assert_eq!(bits, 134);
    assert_eq!(22_u128.checked_pow(30), None);
    // Takeaway: sequences is still usable after the borrowed operations
    assert_eq!(one_more_shift, BigUint::from(gears).pow(31));
    assert!(u128::try_from(&sequences).is_err());
    // Takeaway: parse reads a big integer back from text
    let text = "18736153019903829443036278993864332673024";
    assert_eq!(text.parse::<BigUint>(), Ok(sequences));
    // Watch out: BigUint holds no negative value; BigInt does
    let lowest = num_bigint::BigInt::from(-12);
    assert_eq!(&lowest * &lowest, num_bigint::BigInt::from(144));
    assert!(BigUint::try_from(lowest).is_err());

    decimals();
}

// Code 3.12.4
use rust_decimal::{Decimal, RoundingStrategy};

fn decimals() {
    // Decimal::new(digits, scale): 1250 with 2 places is 12.50
    let fee = Decimal::new(1250, 2);
    let riders = Decimal::new(3, 0);
    let share = fee / riders;
    println!("entry fee: {fee}");
    println!("exact share: {share}");
    let cents = Decimal::new(10, 2) + Decimal::new(20, 2);
    println!("0.10 + 0.20 = {cents}");

    // round to cents; the last rider pays what is left
    let rounded = share.round_dp(2);
    let last_share = fee - rounded - rounded;
    let check = rounded + rounded + last_share;
    println!("shares: {rounded} + {rounded} + {last_share} = {check}");
    // round_dp rounds half to even, as Math.Round does
    let half_cent = Decimal::new(4125, 3);
    let to_even = half_cent.round_dp(2);
    let mode = RoundingStrategy::MidpointAwayFromZero;
    let half_up = half_cent.round_dp_with_strategy(2, mode);
    println!("{half_cent} rounds to {to_even}, or {half_up} away from zero");

    // Takeaway: the scale is kept, and 28 places after a division
    assert_eq!(fee.scale(), 2);
    assert_eq!(cents.scale(), 2);
    assert_eq!(share.scale(), 28);
    assert_eq!(check, fee);
    // Takeaway: f64 rounds half away from zero, round_dp half to even
    assert_eq!((4.125_f64 * 100.0).round() / 100.0, 4.13);
    assert_eq!(to_even, Decimal::new(412, 2));
    // Watch out: dividing by zero; checked_div returns None
    assert_eq!(fee.checked_div(Decimal::ZERO), None);
    assert_eq!(Decimal::MAX.checked_add(Decimal::ONE), None);
    // Watch out: text keeps its scale
    assert_eq!(Decimal::from_str_exact("12.50"), Ok(fee));
    assert_eq!("12.50".parse::<Decimal>(), Ok(fee));
}
