// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.8.2
fn main() {
    let mut readings: [i8; 3] = [12, 15, 9];
    let mut warmest: i8 = i8::MIN;

    // &readings lends each item: reading is a &i8
    let mut index: usize = 0;
    for reading in &readings {
        println!("    reading {index}: {reading}");
        if *reading > warmest {
            warmest = *reading;
        }
        index += 1;
    }
    println!("warmest: {warmest}");

    // &mut readings lends each item for changing: reading is a &mut i8
    index = 0;
    for reading in &mut readings {
        *reading += 1;
        println!("    corrected {index}: {reading}");
        index += 1;
    }

    // Takeaway: the array itself changed
    assert_eq!(readings, [13, 16, 10]);
    // Watch out: an array of i8 is copied, not consumed, by a plain loop
    let mut sum: i16 = 0;
    for reading in readings {
        sum += i16::from(reading);
    }
    assert_eq!((sum, readings[0]), (39, 13));
    // the three headers are iter(), iter_mut() and into_iter()
    let mut count: u8 = 0;
    for _ in readings.iter() {
        count += 1;
    }
    assert_eq!(count, 3);

    consume();
}

// Code 8.8.4
fn consume() {
    let stations = [
        String::from("Hill"),
        String::from("Lake"),
        String::from("Pier"),
    ];
    let mut last = String::new();
    let mut index: usize = 0;

    // plain stations hands the array to the loop: name is a String
    for name in stations {
        println!("    station {index}: {name}");
        // the String moves out of the array: no copy
        last = name;
        index += 1;
    }
    println!("last station: {last}");
}
