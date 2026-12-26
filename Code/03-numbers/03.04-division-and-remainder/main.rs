// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.4.2
fn main() {
    let distance: u32 = 42195;
    let moving_time: u32 = 5400;
    let lowest_point: i16 = -12;

    // both sides are integers: the fraction is dropped
    let whole_kilometers = distance / 1000;
    let minutes = moving_time / 60;
    let steps = lowest_point / 5;
    println!("whole km: {whole_kilometers}, minutes: {minutes}");
    println!("lowest point / 5: {steps}");

    // both sides must be f64, so the conversion is written out
    let distance_km = f64::from(distance) / 1000.0;
    let hours = f64::from(moving_time) / 3600.0;
    let average_speed = distance_km / hours;
    println!("{distance_km} km in {hours} h: {average_speed} km/h");

    // Takeaway: integer division truncates toward zero
    assert_eq!(steps, -2);
    assert_eq!(-7 / 2, -3);
    let _: i16 = steps;
    // Watch out: convert before dividing, not after
    assert_eq!(f64::from(distance / 1000), 42.0);
    assert_eq!(distance_km, 42.195);
    // Watch out: checked_div gives None for a zero divisor
    let laps: u32 = std::hint::black_box(0);
    assert_eq!(distance.checked_div(laps), None);
    assert_eq!(distance.checked_div(3), Some(14065));
    assert_eq!(distance_km / 0.0, f64::INFINITY);

    remainders();
}

// Code 3.4.4
fn remainders() {
    let moving_time: u32 = 5400;
    let lowest_point: i16 = -12;

    // / and % on the same pair, where C# calls DivRem
    let hours = moving_time / 3600;
    let minutes = moving_time % 3600 / 60;
    let seconds = moving_time % 60;
    println!("moving time: {hours} h {minutes} min {seconds} s");
    let (quotient, remainder) = (lowest_point / 5, lowest_point % 5);
    println!("-12 / 5 = {quotient} remainder {remainder}");

    // rem_euclid is never negative, and div_euclid rounds down
    let above_line = lowest_point.rem_euclid(5);
    let contour_line = lowest_point.div_euclid(5) * 5;
    println!("contour line below: {contour_line} m, {above_line} m above it");

    // Takeaway: div_euclid is -3, rem_euclid is the hand-written formula
    assert_eq!(lowest_point.div_euclid(5), -3);
    assert_eq!(above_line, ((lowest_point % 5) + 5) % 5);
    // Watch out: % keeps the sign of the left-hand side
    assert_eq!(12 % -5, 2);
    assert_eq!(-12 % 5, -2);
    // Watch out: rem_euclid stays non-negative for a negative divisor
    assert_eq!(lowest_point.rem_euclid(-5), 3);
    // Watch out: for positive numbers the two families agree
    assert_eq!(moving_time.rem_euclid(60), moving_time % 60);
}
