// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 9.2.2
fn split_shift(minutes: u16) -> (u16, u16) {
    (minutes / 60, minutes % 60)
}

fn main() {
    let mary_shift: u16 = 485;
    let (hours, minutes) = split_shift(mary_shift);
    println!("Mary: {mary_shift} min is {hours} h {minutes} min");

    let parts = split_shift(390);
    println!("John Smith: {} h {} min", parts.0, parts.1);

    let (whole_hours, _) = split_shift(mary_shift);
    println!("Mary, whole hours: {whole_hours}");

    // Watch out: swapped names compile and give the wrong meaning
    let (swapped_minutes, swapped_hours) = split_shift(mary_shift);
    assert_eq!((swapped_minutes, swapped_hours), (8, 5));
}
