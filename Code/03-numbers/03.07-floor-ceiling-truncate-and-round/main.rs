// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.7.2
fn main() {
    let average_speed: f64 = 28.13;
    // percent, a descent
    let gradient: f64 = -3.6;

    println!(
        "speed {average_speed}: floor {}, ceil {}, trunc {}",
        average_speed.floor(),
        average_speed.ceil(),
        average_speed.trunc()
    );
    println!(
        "gradient {gradient}: floor {}, ceil {}, trunc {}",
        gradient.floor(),
        gradient.ceil(),
        gradient.trunc()
    );
    // floor first, then convert with as
    let whole_speed = average_speed.floor() as u8;
    println!("whole km/h: {whole_speed}");

    // Takeaway: the three methods return an f64
    let _: f64 = average_speed.floor();
    assert_eq!(gradient.floor(), -4.0);
    assert_eq!(gradient.trunc(), -3.0);
    // Takeaway: as on its own truncates toward zero
    assert_eq!(gradient as i8, -3);
    assert_eq!(gradient.floor() as i8, -4);
    // Watch out: an integer division rounds up with div_ceil
    let distance: u32 = 42195;
    assert_eq!(distance.div_ceil(1000), 43);
    assert_eq!((distance + 1000 - 1) / 1000, 43);
    // Watch out: the ceiling of -0.4 is negative zero
    let small_descent: f64 = -0.4;
    let zero = small_descent.ceil();
    assert!(zero == 0.0 && zero.is_sign_negative());
    assert_eq!(format!("{zero}"), "-0");
    assert_eq!(format!("{}", zero + 0.0), "0");

    rounding();
}

// Code 3.7.4
fn rounding() {
    let first_split: f64 = 0.5;
    let third_split: f64 = 2.5;
    let raw_speed: f64 = 28.125;

    // round takes a half away from zero, round_ties_even to the even one
    let first_away = first_split.round();
    let first_even = first_split.round_ties_even();
    let third_away = third_split.round();
    let third_even = third_split.round_ties_even();
    println!("{first_split} km: round {first_away}, ties even {first_even}");
    println!("{third_split} km: round {third_away}, ties even {third_even}");

    // two decimals: scale, round, scale back
    let shown = (raw_speed * 100.0).round() / 100.0;
    let shown_even = (raw_speed * 100.0).round_ties_even() / 100.0;
    println!("speed {raw_speed}: round {shown}, ties even {shown_even}");

    // Takeaway: 1.5 rounds to 2 under both rules
    assert_eq!(1.5_f64.round(), 2.0);
    assert_eq!(1.5_f64.round_ties_even(), 2.0);
    // Takeaway: 28.125 is stored exactly, so 2812.5 is a true half
    assert_eq!(raw_speed * 100.0, 2812.5);
    // Watch out: a negative half rounds away from zero, not up
    assert_eq!((-2.5_f64).round(), -3.0);
    assert_eq!((-2.5_f64).round_ties_even(), -2.0);
    // Watch out: round, then as, for a whole number
    assert_eq!(2.7_f64.round() as i32, 3);
    assert_eq!(2.5_f64.round_ties_even() as i32, 2);
}
