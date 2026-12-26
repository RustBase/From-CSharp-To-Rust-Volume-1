// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.3.2
fn main() {
    let climb: u16 = 640;
    let distance: u32 = 42195;
    let average_speed: f64 = 28.13;

    // From widens, and exists only where nothing can be lost
    let climb_total = u32::from(climb);
    let distance_meters = f64::from(distance);
    println!("climb: {climb_total}, distance: {distance_meters}");

    // try_from gives an Err when the value does not fit
    match u8::try_from(climb) {
        Ok(climb_byte) => println!("climb in one byte: {climb_byte}"),
        Err(_) => println!("climb in one byte: does not fit"),
    }

    // as drops the fraction or cuts off the high bits
    let whole_speed = average_speed as u8;
    let cut_climb = climb as u8;
    println!("whole speed: {whole_speed}, climb cut: {cut_climb}");

    // Takeaway: into is the same conversion as from
    let climb_into: u32 = climb.into();
    assert_eq!(climb_into, climb_total);
    // Takeaway: try_from gives Ok when the value fits, and the Err says why
    assert_eq!(u8::try_from(87_u16), Ok(87));
    match u8::try_from(climb) {
        Ok(_) => panic!("640 does not fit a u8"),
        Err(error) => assert_eq!(
            error.to_string(),
            "number too large to fit in target type"
        ),
    }
    // Takeaway: 640 is 0x280, and its low byte is 0x80, 128
    assert_eq!(climb, 0x280);
    assert_eq!(cut_climb, 0x80);
    assert_eq!(whole_speed, 28);
    // Watch out: as from a float saturates, and NaN becomes 0
    let too_fast: f64 = 300.7;
    assert_eq!(too_fast as u8, 255);
    assert_eq!(-12.5_f64 as u8, 0);
    assert_eq!(f64::NAN as i32, 0);
    let climb_meters: f64 = 640.0;
    assert_eq!(climb_meters as u8, 255);
    assert_eq!(1e10_f64 as i32, i32::MAX);
    // Watch out: as truncates toward zero
    assert_eq!(2.7_f64 as i32, 2);
    assert_eq!(-2.7_f64 as i32, -2);
}
