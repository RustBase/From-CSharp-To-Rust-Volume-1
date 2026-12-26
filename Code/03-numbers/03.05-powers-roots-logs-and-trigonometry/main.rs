// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.5.2
fn main() {
    let gears: u8 = 22;
    let mass: f64 = 80.0;
    let sprint_speed: f64 = 12.5;

    // pow on an integer gives an exact integer of the same type
    let sequences = u64::from(gears).pow(3);
    println!("gear sequences over 3 shifts: {sequences}");
    match u64::from(gears).checked_pow(30) {
        Some(count) => println!("gear sequences over 30 shifts: {count}"),
        None => println!("gear sequences over 30 shifts: too big for 64 bits"),
    }
    // powi takes a whole-number exponent, powf a float one
    let energy = 0.5 * mass * sprint_speed.powi(2);
    println!("kinetic energy: {energy} J");
    let speed_gain = 2.0_f64.powf(1.0 / 3.0);
    println!("speed gain from double the power: {speed_gain}");

    // Takeaway: pow stays a u64
    let _: u64 = sequences;
    assert_eq!(sequences, 10648);
    assert_eq!(energy, 6250.0);
    // Watch out: the exponent of powi may be negative
    assert_eq!(2.0_f64.powi(-1), 0.5);
    // Watch out: integer pow overflows like other integer arithmetic
    assert_eq!(u64::from(gears).checked_pow(14), Some(6221821273427820544));
    assert_eq!(u64::from(gears).checked_pow(15), None);
    // Watch out: a double is exact only up to 2 to the 53rd
    assert_eq!(11_u64.pow(16), 45949729863572161);
    assert_eq!(11.0_f64.powi(16) as u64, 45949729863572160);

    roots_and_logs();
}

// Code 3.5.4
use std::f64::consts::PI;

fn roots_and_logs() {
    let climb: f64 = 640.0;
    let run: f64 = 8000.0;
    let distance: f64 = 42195.0;
    let wheel_diameter: f64 = 0.668;

    let slope_length = (climb * climb + run * run).sqrt();
    println!("slope length: {slope_length} m");
    // atan2 takes y before the dot, x as the argument
    let angle = climb.atan2(run);
    let degrees = angle * 180.0 / PI;
    println!("climb angle: {degrees} degrees");
    let natural_log = distance.ln();
    let base10_log = distance.log10();
    println!("ln of distance: {natural_log}, log10: {base10_log}");
    let revolutions = (distance / (PI * wheel_diameter)) as u32;
    println!("wheel turns: {revolutions}");

    // Takeaway: hypot gives the same length
    assert_eq!(climb.hypot(run), slope_length);
    // Takeaway: to_degrees gives the same angle
    assert!((angle.to_degrees() - degrees).abs() < 1e-12);
    // Watch out: swapping atan2's arguments gives the other angle
    assert!((run.atan2(climb) * 180.0 / PI - 85.426).abs() < 0.001);
    // Watch out: out-of-range inputs give NaN or infinity
    assert!((-1.0_f64).sqrt().is_nan());
    assert_eq!(0.0_f64.ln(), f64::NEG_INFINITY);
    // Watch out: isqrt on an integer
    assert_eq!(640_u32.isqrt(), 25);
    assert_eq!(distance.log(10.0).floor(), base10_log.floor());
}
