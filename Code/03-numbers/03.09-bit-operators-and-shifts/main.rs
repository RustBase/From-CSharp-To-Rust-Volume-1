// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.9.2
const GPS: u8 = 0b0000_0001;
const HEART_RATE: u8 = 0b0000_0010;
const CADENCE: u8 = 0b0000_0100;
const POWER: u8 = 0b0000_1000;
const LOW_BATTERY: u8 = 0b1000_0000;

fn main() {
    let mut status: u8 = GPS | HEART_RATE | CADENCE;
    println!("status: {status}");
    if status & CADENCE != 0 {
        println!("cadence sensor: connected");
    }
    if status & POWER != 0 {
        println!("power meter: connected");
    } else {
        println!("power meter: not connected");
    }

    // set, clear and toggle; ! is C#'s ~, and a u8 stays a u8
    status |= LOW_BATTERY;
    status &= !HEART_RATE;
    status ^= GPS;
    println!("after low battery, strap off, GPS lost: {status}");

    // Takeaway: the flags give 7, then 132
    assert_eq!(GPS | HEART_RATE | CADENCE, 7);
    assert_eq!(status, 132);
    // Takeaway: !HEART_RATE is a u8, so no cast is needed
    assert_eq!(!HEART_RATE, 0b1111_1101_u8);
    // Takeaway: & binds more tightly than !=
    assert_eq!(status & CADENCE != 0, (status & CADENCE) != 0);
    assert_eq!(1_u8 << 3, POWER);

    shift_and_count();
}

// Code 3.9.4
fn shift_and_count() {
    // the status byte at the end of the last program: 132
    let final_status: u8 = 0b1000_0100;
    let battery_bit = final_status >> 7;
    println!("low battery bit: {battery_bit}");

    // >> keeps the sign of an i32; on a u32 it fills with zeros, like >>>
    let lowest_point: i32 = -12;
    let halved = lowest_point >> 1;
    let zero_filled = (lowest_point as u32) >> 1;
    println!("lowest point {lowest_point} >> 1: {halved}");
    println!("as unsigned: {zero_filled}");

    // counting and rotating are methods on the number
    let sensors_on = final_status.count_ones();
    let lowest_set_bit = final_status.trailing_zeros();
    let top_zeros = final_status.leading_zeros();
    let rotated = final_status.rotate_left(1);
    println!("bits set: {sensors_on}, lowest set bit: {lowest_set_bit}");
    println!("leading zeros: {top_zeros}, rotated left by 1: {rotated}");

    // Takeaway: the type decides how >> fills
    assert_eq!(halved, -6);
    assert_eq!(zero_filled, 2_147_483_642);
    // Takeaway: counts within the eight bits of a u8
    assert_eq!((sensors_on, lowest_set_bit, top_zeros, rotated), (2, 2, 0, 9));
    assert_eq!(rotated.rotate_right(1), final_status);
    assert_eq!(7_u8.leading_zeros(), 5);
    assert_eq!(7_u32.leading_zeros(), 29);
    // Watch out: a u8 stays a u8, so bits shifted out are gone
    assert_eq!(0b1111_0000_u8 << 4, 0);
    assert_eq!(u32::from(0b1111_0000_u8) << 4, 3840);
    // Watch out: shift counts are not masked unless asked
    assert_eq!(1_i32.checked_shl(33), None);
    assert_eq!(1_i32.wrapping_shl(33), 2);
}
