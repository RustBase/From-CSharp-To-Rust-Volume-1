// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.13.2
use rand::RngExt;

fn main() {
    // a generator seeded for each thread; 1..=6 includes the 6
    let route: u8 = rand::random_range(1..=6);
    let effort: f64 = rand::random();
    let route_ok = if route >= 1 && route <= 6 { "yes" } else { "no" };
    let effort_ok = if effort >= 0.0 && effort < 1.0 { "yes" } else { "no" };
    println!("route is between 1 and 6: {route_ok}");
    println!("effort is at least 0 and below 1: {effort_ok}");

    // that generator, kept in a variable; mut, as each draw changes it
    let mut generator = rand::rng();
    let tomorrow: u8 = generator.random_range(1..=6);
    let tomorrow_ok = if tomorrow >= 1 && tomorrow <= 6 { "yes" } else { "no" };
    println!("tomorrow's route is between 1 and 6: {tomorrow_ok}");

    // Takeaway: the ranges hold on every run
    assert!(route >= 1 && route <= 6);
    assert!(effort >= 0.0 && effort < 1.0);
    assert!(tomorrow >= 1 && tomorrow <= 6);
    // Watch out: 1..6 leaves the 6 out, like Next(1, 6)
    let below_six: u8 = generator.random_range(1..6);
    assert!(below_six >= 1 && below_six <= 5);
    // Watch out: an empty range is an error
    assert!(rand::distr::Uniform::new(7_u8, 1).is_err());

    seeded();
}

// Code 3.13.4
use rand::SeedableRng;
use rand::rngs::StdRng;

fn seeded() {
    // two generators with the same seed give the same numbers
    let mut first = StdRng::seed_from_u64(42);
    let mut second = StdRng::seed_from_u64(42);
    let first_route: u8 = first.random_range(1..=6);
    let second_route: u8 = second.random_range(1..=6);
    let same = if first_route == second_route { "yes" } else { "no" };
    println!("same seed, same route: {same}");

    // Takeaway: the same seed gives the same route
    assert_eq!(first_route, second_route);
}
