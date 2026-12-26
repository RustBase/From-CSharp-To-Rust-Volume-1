// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.6.2
fn main() {
    let discount_percent: u8 = 10;
    let latte: u32 = 344;
    println!("latte, rounded: {}", round_to_ten(latte));

    fn round_to_ten(cents: u32) -> u32 {
        (cents + 5) / 10 * 10
    }

    let discounted = |price: u32| {
        price - price * u32::from(discount_percent) / 100
    };
    println!("with discount: {}", round_to_ten(discounted(latte)));

    fn discounted_by(price: u32, percent: u8) -> u32 {
        price - price * u32::from(percent) / 100
    }
    println!("with 20% off: {}", round_to_ten(discounted_by(latte, 20)));

    // Watch out: an inner let may reuse a name; the outer one comes back
    let price: u32 = 340;
    {
        let price = price - 34;
        assert_eq!(price, 306);
    }
    assert_eq!(price, 340);
}
