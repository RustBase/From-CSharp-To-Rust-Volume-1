// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.7.2
fn main() {
    let mut tips: u32 = 0;
    let mut add_tip = |cents: u32| tips += cents;
    add_tip(50);
    add_tip(20);
    println!("tips: {tips}");
    let mut afternoon = move |cents: u32| {
        tips += cents;
        tips
    };
    println!("afternoon total: {}", afternoon(30));
    println!("tips: {tips}");

    // Watch out: the move closure keeps counting on its own copy
    assert_eq!(afternoon(10), 110);
    assert_eq!(tips, 70);
    return_closures();
    store_closures();
}

// Code 9.7.4
fn make_discount(percent: u8) -> impl Fn(u32) -> u32 {
    move |price| price - price * u32::from(percent) / 100
}

fn tip_counter() -> impl FnMut(u32) -> u32 {
    let mut tips: u32 = 0;
    move |cents| {
        tips += cents;
        tips
    }
}

fn return_closures() {
    let loyalty = make_discount(10);
    println!("loyalty latte: {}", loyalty(340));
    let mut counter = tip_counter();
    counter(25);
    println!("counter: {}", counter(25));
}

// Code 9.7.6
fn rule_for(hour: u8) -> Box<dyn Fn(u32) -> u32> {
    let percent: u8 = 10;
    if (15..17).contains(&hour) {
        Box::new(|price| price - 50)
    } else {
        Box::new(move |price| price - price * u32::from(percent) / 100)
    }
}

fn store_closures() {
    let rules: [Box<dyn Fn(u32) -> u32>; 2] = [rule_for(15), rule_for(10)];
    for (index, rule) in rules.iter().enumerate() {
        println!("    rule {index}: latte {}", rule(340));
    }
}
