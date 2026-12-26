// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.10.2
// any sequence a for loop can walk, with u32 items: IEnumerable<uint>
fn total(prices: impl IntoIterator<Item = u32>) -> u32 {
    let mut sum: u32 = 0;
    for price in prices {
        sum += price;
    }
    sum
}

fn main() {
    let order: [u32; 3] = [250, 340, 295];
    println!("order total: {}", total(order));
    println!("sample total: {}", total(250..253));
    println!("empty order: {}", total([]));

    // Takeaway: an Option is a sequence of zero or one items
    assert_eq!(total(Some(340)), 340);
    // Watch out: a range passed twice must be cloned the first time
    let sample = 250..253;
    assert_eq!(total(sample.clone()) + total(sample), 1506);

    names();
}

// Code 9.10.4
// anything that can lend a &str: a literal, a &String, a String
fn label(name: impl AsRef<str>) -> String {
    let name = name.as_ref();
    format!("order for {name} ({} letters)", name.chars().count())
}

fn names() {
    let regular = String::from("John Smith");
    println!("label: {}", label("Mary"));
    println!("label: {}", label(&regular));
    println!("label: {}", label(regular));

    // Takeaway: the same idea for paths, impl AsRef<Path>
    let receipt = std::path::Path::new("receipts/mary.txt");
    assert_eq!(receipt.as_os_str(), "receipts/mary.txt");
}
