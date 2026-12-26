// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.10.2
fn main() {
    let readings: [i8; 3] = [12, 15, 9];

    // 0..len counts 0, 1, 2: the end is left out, as with j < Length
    for j in 0..readings.len() {
        println!("    hour {j}: {}", readings[j]);
    }
    // 6..=18 includes 18, as with hour <= 18
    for hour in 6..=18_u8 {
        if hour % 6 == 0 {
            println!("    check at {hour}");
        }
    }

    // Watch out: a range takes an end, not a count
    let mut numbers: u8 = 0;
    for _ in 2..5 {
        numbers += 1;
    }
    assert_eq!(numbers, 3);
    // Watch out: 5..1 is empty, with no error
    let mut ran: u8 = 0;
    for _ in 5..1 {
        ran += 1;
    }
    assert_eq!(ran, 0);

    countdown();
}

// Code 8.10.4
fn countdown() {
    let morning: [i8; 3] = [12, 15, 9];

    // rev() walks the range from its other end
    for minutes in (1..=3_u8).rev() {
        println!("    upload in {minutes}");
    }
    // step_by(8) takes the first value, then every eighth one
    for hour in (0..24_u8).step_by(8) {
        println!("    self-check at {hour}");
    }
    // iter() is the method version of &morning, which rev() can follow
    for (hour, reading) in morning.iter().enumerate().rev() {
        println!("    newest first, hour {hour}: {reading}");
    }

    // Watch out: (0..5).rev() starts at 4
    let mut first: u8 = 99;
    for n in (0..5_u8).rev() {
        first = n;
        break;
    }
    assert_eq!(first, 4);
}
