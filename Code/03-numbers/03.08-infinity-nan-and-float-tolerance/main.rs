// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.8.2
fn main() {
    let distance_km = 42.195_f64;
    let moving_hours = 5400.0_f64 / 3600.0;
    let paused_hours = 0.0_f64;
    // dividing an f64 by zero gives infinity or NaN, never a panic
    let speed = distance_km / moving_hours;
    let paused_speed = distance_km / paused_hours;
    let empty_speed = 0.0 / paused_hours;
    if speed.is_finite() {
        println!("speed over {moving_hours} h: {speed} km/h");
    }
    if paused_speed.is_infinite() {
        println!("speed over {paused_hours} h: infinite");
    }
    if empty_speed.is_nan() {
        println!("empty ride: speed is {empty_speed}");
    }

    // infinity is a starting point that any real lap beats
    let best_lap = f64::INFINITY;
    let lap_minutes = 12.5_f64;
    if lap_minutes < best_lap {
        println!("new best lap: {lap_minutes} min");
    }

    // Takeaway: infinity and NaN, no panic
    assert_eq!(paused_speed, f64::INFINITY);
    assert_eq!(-distance_km / paused_hours, f64::NEG_INFINITY);
    assert!(empty_speed.is_nan() && !empty_speed.is_finite());
    assert!(!paused_speed.is_finite());
    // Takeaway: NEG_INFINITY starts a running maximum
    assert!(lap_minutes > f64::NEG_INFINITY);
    // Watch out: NaN equals nothing, itself included
    assert!(empty_speed != empty_speed);
    // Watch out: infinity prints inf, NaN prints NaN
    assert_eq!(format!("{paused_speed}"), "inf");
    assert_eq!(format!("{}", -paused_speed), "-inf");
    assert_eq!(format!("{empty_speed}"), "NaN");
    // Watch out: integer division by zero has no infinity
    let distance_meters: u32 = 42195;
    let paused_seconds: u32 = 0;
    assert_eq!(distance_meters.checked_div(paused_seconds), None);

    tolerance();
}

// Code 3.8.4
fn tolerance() {
    let sum = 0.1_f64 + 0.2;
    let bike = 42.195_f64;
    let phone = 10.1_f64 + 14.7 + 17.395;
    let exact = if sum == 0.3 { "yes" } else { "no" };
    println!("0.1 + 0.2 == 0.3: {exact}");
    println!("phone {phone} km, bike {bike} km");
    let same_exactly = if phone == bike { "yes" } else { "no" };
    println!("same reading exactly: {same_exactly}");

    // an absolute tolerance, in the readings' own unit: one meter
    let meter = 0.001;
    let close = (phone - bike).abs() < meter;
    let to_the_meter = if close { "yes" } else { "no" };
    println!("same reading to the meter: {to_the_meter}");

    // a relative tolerance, machine epsilon scaled by the readings
    let scale = phone.abs().max(bike.abs());
    let near = (phone - bike).abs() <= f64::EPSILON * scale;
    let relative = if near { "yes" } else { "no" };
    println!("same reading relative to size: {relative}");

    // Takeaway: the same small errors as C#
    assert!(sum != 0.3);
    assert_eq!(format!("{phone}"), "42.19499999999999");
    // Takeaway: f64::EPSILON is machine epsilon
    assert_eq!(f64::EPSILON, 1.0_f64.next_up() - 1.0);
    assert_eq!(f64::EPSILON, 2.220446049250313e-16);
    // Watch out: C#'s double.Epsilon is the smallest positive f64
    assert_eq!(f64::from_bits(1), 0.0_f64.next_up());
    assert_eq!(f64::from_bits(1), 5e-324);
    // Watch out: as a tolerance it is an exact comparison in disguise
    assert!(!((phone - bike).abs() < f64::from_bits(1)));
    assert!(!((phone - bike).abs() < f64::EPSILON));
    assert_eq!(bike.next_up() - bike, 32.0 * f64::EPSILON);
    // Watch out: NaN fails every tolerance test
    assert!(!((f64::NAN - 0.3).abs() < 1e-9));
}
