// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

fn main() {
    coffee();
    orders();
    overloads();
}

// Code 9.11.2
// a missing argument is an Option; the default lives in the body
fn make_coffee(drink: &str, shots: Option<u8>, oat: Option<bool>) -> String {
    let shots = shots.unwrap_or(1);
    let oat = oat.unwrap_or(false);
    let unit = if shots == 1 { "shot" } else { "shots" };
    let milk = if oat { ", oat milk" } else { "" };
    format!("{drink}, {shots} {unit}{milk}")
}

fn coffee() {
    println!("coffee: {}", make_coffee("latte", None, None));
    println!("coffee: {}", make_coffee("latte", Some(2), None));
    // a named variable stands in for the named argument oat:
    let oat = Some(true);
    println!("coffee: {}", make_coffee("espresso", None, oat));
}

// Code 9.11.4
// a slice takes any number of prices; the caller writes the brackets
fn order_total(prices: &[u32]) -> u32 {
    let mut total: u32 = 0;
    for price in prices {
        total += price;
    }
    total
}

// the slice is an ordinary parameter, so it may come first
fn total_with_tip(prices: &[u32], tip: u32) -> u32 {
    order_total(prices) + tip
}

fn orders() {
    println!("order: {}", order_total(&[250, 340, 295]));
    println!("empty order: {}", order_total(&[]));
    println!("with tip: {}", total_with_tip(&[250, 340], 50));
}

// Code 9.11.6
// one name per version, as the standard library does
fn price_of_cups(cups: u32) -> u32 {
    cups * 250
}

fn price_of_item(name: &str) -> u32 {
    match name {
        "espresso" => 250,
        "latte" => 340,
        "muffin" => 295,
        _ => 0,
    }
}

fn price_of_items(name: &str, count: u32) -> u32 {
    price_of_item(name) * count
}

fn overloads() {
    println!("3 espressos: {}", price_of_cups(3));
    println!("latte: {}", price_of_item("latte"));
    println!("2 muffins: {}", price_of_items("muffin", 2));
}
