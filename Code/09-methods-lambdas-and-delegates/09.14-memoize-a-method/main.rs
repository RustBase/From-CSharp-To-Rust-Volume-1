// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.14.2
use cached::Cached;
use cached::macros::cached;

// #[cached] wraps the function in a global map from argument to result
#[cached]
fn ways(cents: u32) -> u64 {
    let mut total: u64 = if cents == 0 { 1 } else { 0 };
    for coin in [1, 2, 5] {
        if coin <= cents {
            total += ways(cents - coin);
        }
    }
    total
}

fn main() {
    let amount: u32 = 40;
    println!("ways to pay {amount} cents: {}", ways(amount));
    let computed = WAYS.read().cache_misses().unwrap_or(0);
    println!("results computed: {computed}");
    println!("ways to pay {amount} cents again: {}", ways(amount));
    let computed = WAYS.read().cache_misses().unwrap_or(0);
    println!("results computed: {computed}");

    // Watch out: one cache for the whole program, until it is cleared
    assert_eq!(WAYS.read().cache_size(), 41);
    assert_eq!(ways_no_cache(10), ways(10));
    assert_eq!(ways_bounded(amount), ways(amount));
    assert!(WAYS_BOUNDED.read().cache_size() <= 10);
    WAYS.write().cache_clear();
    assert_eq!(WAYS.read().cache_size(), 0);

    by_hand();
}

// Watch out: max_size keeps only the most recent results
#[cached(max_size = 10)]
fn ways_bounded(cents: u32) -> u64 {
    let mut total: u64 = if cents == 0 { 1 } else { 0 };
    for coin in [1, 2, 5] {
        if coin <= cents {
            total += ways_bounded(cents - coin);
        }
    }
    total
}

// Code 9.14.4
// one slot per amount, owned by the caller and lent as &mut
fn ways_memo(cents: usize, memo: &mut [Option<u64>]) -> u64 {
    if let Some(known) = memo[cents] {
        return known;
    }
    let mut total: u64 = if cents == 0 { 1 } else { 0 };
    for coin in [1, 2, 5] {
        if coin <= cents {
            total += ways_memo(cents - coin, memo);
        }
    }
    memo[cents] = Some(total);
    total
}

fn by_hand() {
    let mut memo: [Option<u64>; 41] = [None; 41];
    println!("by hand: {}", ways_memo(40, &mut memo));
    // count the filled slots; filter is LINQ's Where (Chapter 17)
    let filled = memo.iter().filter(|slot| slot.is_some()).count();
    println!("slots filled: {filled}");

    // Watch out: past the end, get gives None where memo[41] panics
    assert_eq!(memo.get(41), None);
}
