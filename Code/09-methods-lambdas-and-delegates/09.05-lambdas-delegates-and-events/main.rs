// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.5.2
fn apply(price: u32, rule: impl Fn(u32) -> u32) -> u32 {
    rule(price)
}

fn happy_hour(price: u32) -> u32 {
    price / 2
}

fn main() {
    let latte: u32 = 340;
    let discount = |price| price - price * 10 / 100;
    println!("latte with discount: {}", discount(latte));
    println!("through apply: {}", apply(latte, discount));
    println!("happy hour: {}", apply(latte, happy_hour));

    // Takeaway: a fn item fits a function pointer type
    let rule: fn(u32) -> u32 = happy_hour;
    assert_eq!(rule(340), 170);
    kinds();
    events();
}

// Code 9.5.4
fn serve(cups: u8, mut on_cup: impl FnMut()) {
    for cup in 0..cups {
        println!("    serving cup {cup}");
        on_cup();
    }
}

fn close_till(hand_over: impl FnOnce() -> String) -> String {
    hand_over()
}

fn kinds() {
    let mut cups_sold: u8 = 0;
    serve(3, || cups_sold += 1);
    println!("cups sold: {cups_sold}");
    let receipt = String::from("Mary paid 885");
    println!("closing: {}", close_till(|| receipt));
}

// Code 9.5.6
fn place_order(total: u32, handlers: &[Box<dyn Fn(u32)>]) {
    for handler in handlers {
        handler(total);
    }
}

fn events() {
    let customer = "Mary";
    let order_placed: [Box<dyn Fn(u32)>; 2] = [
        Box::new(|total| println!("kitchen: start order of {total} cents")),
        Box::new(move |total| println!("screen: {customer}, {total} cents")),
    ];
    place_order(885, &order_placed);

    // Watch out: no subscribers is an empty slice, and nothing runs
    place_order(340, &[]);
}
