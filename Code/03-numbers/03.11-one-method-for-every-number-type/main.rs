// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 3.11.2
fn main() {
    // the same line, compiled once for each type, thanks to shadowing
    let (first, second, third) = (640_u16, 410_u16, 275_u16);
    let meters = first + second + third;
    let (first, second, third) = (640_000_u32, 410_000_u32, 275_000_u32);
    let millimeters = first + second + third;
    let (first, second, third) = (640.5_f64, 410.25_f64, 275.5_f64);
    let barometer = first + second + third;
    println!("total climb: {meters} m, {millimeters} mm");
    println!("total by barometer: {barometer} m");

    // every number type has a max method of its own
    let highest_meters = 640_u16.max(410).max(275);
    let highest_millimeters = 640_000_u32.max(410_000).max(275_000);
    let highest_barometer = 640.5_f64.max(410.25).max(275.5);
    println!("highest climb: {highest_meters} m, {highest_millimeters} mm");
    println!("highest by barometer: {highest_barometer} m");

    // Takeaway: three additions, three types
    assert_eq!((meters, millimeters, barometer), (1325, 1_325_000, 1326.25));
    assert_eq!(std::any::type_name_of_val(&meters), "u16");
    assert_eq!(std::any::type_name_of_val(&millimeters), "u32");
    // Takeaway: max on each type
    assert_eq!((highest_meters, highest_millimeters), (640, 640_000));
    assert_eq!(highest_barometer, 640.5);
    // Watch out: types do not mix; widen first
    assert_eq!(millimeters - u32::from(meters) * 1000, 0);
    // Watch out: the same line follows each type's own rules
    assert_eq!(meters / 3, 441);
    assert_eq!(barometer / 3.0, 442.0833333333333);
    // Watch out: integers have pow, floats powi and powf
    assert_eq!(640_u32.pow(2), 409_600);
    assert_eq!(640.0_f64.powi(2), 409_600.0);
    assert_eq!(640.0_f64.powf(2.0), 409_600.0);
    // Watch out: abs on signed types and floats
    assert_eq!((-275_i16).abs(), 275);
    assert_eq!((-275.5_f64).abs(), 275.5);
}
