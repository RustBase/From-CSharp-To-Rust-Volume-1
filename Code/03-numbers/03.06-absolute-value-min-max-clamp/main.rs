// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.6.2
fn main() {
    let lowest_point: i16 = -12;
    let cadence: u8 = 87;
    // a sensor glitch
    let spike: u8 = 135;
    let average_speed: f64 = 28.13;
    let fastest_lap: f64 = 31.5;

    let depth = lowest_point.abs();
    println!("lowest point: {depth} m below sea level");
    let higher = cadence.max(spike);
    let lower = cadence.min(spike);
    println!("higher cadence: {higher}, lower cadence: {lower}");
    let faster = average_speed.max(fastest_lap);
    println!("faster speed: {faster} km/h");
    // the bounds take the u8 type of the value
    let kept = cadence.clamp(60, 120);
    let clamped = spike.clamp(60, 120);
    println!("cadence clamped: {kept}, spike clamped: {clamped}");

    // Takeaway: abs keeps the type, and cmp::max gives the same answer
    let _: i16 = depth;
    let _: u8 = clamped;
    assert_eq!(std::cmp::max(cadence, spike), higher);
    assert_eq!((kept, clamped), (87, 120));
    // Watch out: the absolute value of i16::MIN does not fit an i16
    assert_eq!(i16::MIN.checked_abs(), None);
    assert_eq!(i16::MIN.wrapping_abs(), i16::MIN);
    assert_eq!(i16::MIN.unsigned_abs(), 32768_u16);
    // Watch out: f64::max and f64::min ignore a NaN
    assert_eq!(f64::NAN.max(average_speed), 28.13);
    assert_eq!(f64::NAN.min(average_speed), 28.13);
}
