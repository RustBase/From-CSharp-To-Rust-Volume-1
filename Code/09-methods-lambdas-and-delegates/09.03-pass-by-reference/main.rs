// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.3.2
fn order_total(prices: &[u32]) -> u32 {
    let mut total = 0;
    for price in prices {
        total += price;
    }
    total
}

fn show_till(till: &u32) {
    println!("till: {till}");
}

fn main() {
    let order: [u32; 3] = [250, 340, 295];
    let two_espressos: [u32; 2] = [250, 250];
    println!("order total: {}", order_total(&order));
    println!("two espressos: {}", order_total(&two_espressos));
    let till: u32 = 590;
    show_till(&till);

    // Takeaway: the caller still owns its array after lending it
    assert_eq!(order, [250, 340, 295]);
    change();
    hand_over();
}

// Code 9.3.4
fn add_to_till(till: &mut u32, price: u32) {
    *till += price;
}

fn raise_prices(prices: &mut [u32], cents: u32) {
    for price in prices {
        *price += cents;
    }
}

fn change() {
    let mut till: u32 = 0;
    add_to_till(&mut till, 250);
    add_to_till(&mut till, 340);
    println!("till after two sales: {till}");
    let mut prices: [u32; 3] = [250, 340, 295];
    raise_prices(&mut prices, 10);
    println!("new prices: {:?}", prices);
}

// Code 9.3.6
fn total_with_first_free(mut prices: [u32; 3]) -> u32 {
    prices[0] = 0;
    prices[0] + prices[1] + prices[2]
}

fn opening_float() -> u32 {
    5000
}

fn hand_over() {
    let prices: [u32; 3] = [250, 340, 295];
    let total = total_with_first_free(prices);
    println!("first item free: {total}");
    println!("first price still: {}", prices[0]);
    let cash = opening_float();
    println!("opening float: {cash}");
}
