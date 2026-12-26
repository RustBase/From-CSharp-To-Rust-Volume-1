// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.1.2
fn main() {
    let temperature: i8 = 21;
    if temperature < 10 {
        println!("{temperature} degrees: cold");
    } else if temperature < 20 {
        println!("{temperature} degrees: mild");
    } else {
        println!("{temperature} degrees: warm");
    }
    // Check: run the other sections
    no_else();
    as_a_value();
    branch_with_work();
}

// Code 8.1.4
fn no_else() {
    let temperature: i8 = 21;
    let station = "WX-07";
    if temperature >= 18 && temperature <= 25 {
        println!("{station}: good weather for a site visit");
    }
    if temperature > 30 {
        println!("{station}: check the cooling fan");
    }
}

// Code 8.1.6
fn as_a_value() {
    let temperature: i8 = 21;
    let label = if temperature < 20 { "cool" } else { "warm" };
    println!("label: {label}");
    let band = if temperature < 10 {
        "cold"
    } else if temperature < 20 {
        "mild"
    } else {
        "warm"
    };
    println!("band: {band}");

    // Takeaway: the same chain with a colder reading
    let cold: i8 = 4;
    assert_eq!(if cold < 10 { "cold" } else { "warm" }, "cold");
}

// Code 8.1.8
fn branch_with_work() {
    let temperature: i8 = 21;
    let to_add = if temperature < 18 { 18 - temperature } else { 0 };
    let heating = if to_add > 0 { "on" } else { "off" };
    println!("heating: {heating}, {to_add} degrees to add");
    let advice = if temperature > 20 {
        let margin = temperature - 20;
        format!("open the vents ({margin} above 20)")
    } else {
        String::from("keep the vents closed")
    };
    println!("advice: {advice}");
}
