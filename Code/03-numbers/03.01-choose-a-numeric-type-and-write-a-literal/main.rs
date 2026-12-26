// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.1.2
fn main() {
    // meters, never negative
    let distance: u32 = 42195;
    // meters, may be below sea level
    let lowest_point: i16 = -12;
    let cadence: u8 = 87;
    let battery: u8 = 73;
    // Unix time in milliseconds
    let started_at: i64 = 1764748800000;
    // no type written: an i32, as var gives an int
    let moving_time = 5400;
    // no type written: an f64, as var gives a double
    let average_speed = 28.13;
    // a usize, where C#'s Length is an int
    let name_length = "river loop".len();
    println!("distance: {distance} m, lowest point: {lowest_point} m");
    println!("cadence: {cadence}, battery: {battery}%");
    println!("started at: {started_at} ms, moving time: {moving_time} s");
    println!("average speed: {average_speed} km/h");
    println!("name length: {name_length}");

    // Takeaway: the defaults are i32 and f64, and len gives a usize
    let _: i32 = moving_time;
    let _: f64 = average_speed;
    let _: usize = name_length;
    assert_eq!(name_length, 10);
    // Takeaway: two u8 values add up to a u8
    let both: u8 = cadence + battery;
    assert_eq!(both, 160);
    // Watch out: to mix two types, convert one side first
    assert_eq!(i64::from(distance) + i64::from(lowest_point), 42183);
    assert_eq!(std::mem::size_of::<i16>(), 2);

    literals();
    ranges();
}

// Code 3.1.4
fn literals() {
    // hexadecimal and binary, written as in C#
    let status_mask: u8 = 0xFF;
    let sensor_flags: u8 = 0b1010_0001;
    // octal, which C# does not have
    let export_mode: u16 = 0o644;
    // a suffix names the type
    let distance = 42_195_u32;
    let started_at = 1_764_748_800_000_i64;
    let tire_pressure = 6.5_f32;
    // one ASCII character as a u8
    let packet_kind = b'C';
    println!("mask: {status_mask}, flags: {sensor_flags}, mode: {export_mode}");
    println!("distance: {distance}, started at: {started_at}");
    println!("tire pressure: {tire_pressure} bar, packet kind: {packet_kind}");

    // Takeaway: the suffix gives the literal its type
    let _: u32 = distance;
    let _: i64 = started_at;
    let _: f32 = tire_pressure;
    let _: u8 = packet_kind;
    assert_eq!((status_mask, sensor_flags, export_mode), (255, 161, 420));
    assert_eq!(packet_kind, 67);
    // Takeaway: a type on the let does the same as a suffix
    let annotated: f32 = 6.5;
    assert_eq!(annotated, tire_pressure);
    // Watch out: a literal past i32 needs a type
    let lifetime_meters: u64 = 3_000_000_000;
    assert_eq!(lifetime_meters, 3_000_000_000_u64);
}

// Code 3.1.6
fn ranges() {
    let cadence: u8 = 87;
    // the room left before the u8 runs out
    let headroom = u8::MAX - cadence;
    println!("cadence: {} to {}, headroom: {headroom}", u8::MIN, u8::MAX);
    println!("distance: {} to {}", u32::MIN, u32::MAX);
    println!("lowest point: {} to {}", i16::MIN, i16::MAX);
    println!("start time: {} to {}", i64::MIN, i64::MAX);

    // Takeaway: the headroom stays a u8
    let _: u8 = headroom;
    assert_eq!(headroom, 168);
    // Watch out: f64::MIN is the most negative f64, not the smallest positive
    assert_eq!(f64::MIN, -f64::MAX);
    assert!(f64::MIN_POSITIVE > 0.0 && f64::MIN_POSITIVE < 2.3e-308);
    assert!(5e-324_f64 > 0.0 && 5e-324_f64 < f64::MIN_POSITIVE);
    assert_eq!(5e-324_f64 / 2.0, 0.0);
}
