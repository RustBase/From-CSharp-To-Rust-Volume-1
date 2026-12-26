// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.5.2
fn main() {
    let mut temperature: i8 = 12;
    let mut steps: u8 = 0;
    while temperature <= 20 {
        temperature += 3;
        steps += 1;
        println!("    step {steps}: {temperature} degrees");
    }
    println!("passed 20 after {steps} steps");
    // Check: run the other sections
    with_limit();
    do_while();
    low_start();
}

// Code 8.5.4
fn with_limit() {
    let mut cold_start: i8 = -4;
    let mut tries: u8 = 0;
    while cold_start <= 20 && tries < 5 {
        cold_start += 3;
        tries += 1;
    }
    println!("gave up at {cold_start} degrees after {tries} steps");

    // Watch out: a while loop may run zero times
    let mut passes: u8 = 0;
    let battery: u8 = 8;
    while battery >= 10 {
        passes += 1;
    }
    assert_eq!(passes, 0);
}

// Code 8.5.6
fn do_while() {
    let mut battery: u8 = 22;
    let mut readings: u8 = 0;
    loop {
        readings += 1;
        battery -= 6;
        println!("    reading {readings}: battery {battery}%");
        if battery < 10 {
            println!("    battery below 10%, stopping");
            break;
        }
    }
    println!("stopped after {readings} readings");
}

// Code 8.5.8
fn low_start() {
    let mut low_battery: u8 = 8;
    let mut low_readings: u8 = 0;
    loop {
        low_readings += 1;
        low_battery -= 6;
        println!("    low start {low_readings}: battery {low_battery}%");
        if !(low_battery >= 10) {
            println!("    battery below 10%, stopping");
            break;
        }
    }

    // Watch out: continue skips a check placed at the end
    let mut passes: u8 = 0;
    loop {
        passes += 1;
        if passes == 1 {
            continue;
        }
        if !(passes < 1) {
            break;
        }
    }
    assert_eq!(passes, 2);
}
