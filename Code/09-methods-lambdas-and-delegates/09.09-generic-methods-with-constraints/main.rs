// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.9.2
// T: PartialOrd + Copy is where T : IComparable<T>, plus "can be copied"
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut maximum = items[0];
    for &item in items {
        if item > maximum {
            maximum = item;
        }
    }
    maximum
}

fn main() {
    let order: [u16; 3] = [250, 340, 295];
    let bean_weights: [f64; 3] = [0.125, 0.25, 0.2];
    println!("dearest item: {}", largest(&order));
    println!("heaviest bag: {}", largest(&bean_weights));

    // Takeaway: the turbofish names T instead of inferring it
    assert_eq!(largest::<u16>(&order), 340);
    // Watch out: NaN first stays, because every > with NaN is false
    assert!(largest(&[f64::NAN, 1.0]).is_nan());
    assert_eq!(largest(&[1.0, f64::NAN]), 1.0);

    names();
}

// Code 9.9.4
// a where clause holds the bounds; no Copy, so return a reference
fn largest_ref<T>(items: &[T]) -> &T
where
    T: PartialOrd,
{
    let mut maximum = &items[0];
    for item in items {
        if item > maximum {
            maximum = item;
        }
    }
    maximum
}

fn names() {
    let customers = [String::from("Mary"), String::from("John Smith")];
    println!("last customer: {}", largest_ref(&customers));
}
