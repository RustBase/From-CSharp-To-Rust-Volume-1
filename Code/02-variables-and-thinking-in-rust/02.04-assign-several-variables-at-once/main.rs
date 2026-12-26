// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.4.2
fn main() {
    let mut today = 21.5;
    let mut yesterday = 18.5;
    println!("before: today {today}, yesterday {yesterday}");
    (today, yesterday) = (yesterday, today);
    println!("after: today {today}, yesterday {yesterday}");
    let (low, high) = (14.0, 21.5);
    println!("range: {low} to {high}");

    // Takeaway 1: the swap needed no temporary variable
    assert_eq!((today, yesterday), (18.5, 21.5));
    // Takeaway 2: 14.0 prints as 14
    assert_eq!(format!("{low}"), "14");

    chained_assignment();
    discards();
}

// Code 2.4.4
fn chained_assignment() {
    let mut readings = 4;
    let mut gusts = 2;
    println!("before midnight: {readings} readings, {gusts} gusts");
    readings = 0;
    gusts = 0;
    println!("after midnight: {readings} readings, {gusts} gusts");

    // Takeaway 4: a tuple assignment resets both on one line
    (readings, gusts) = (3, 1);
    assert_eq!((readings, gusts), (3, 1));
    (readings, gusts) = (0, 0);
    assert_eq!((readings, gusts), (0, 0));
    // Watch out: the value of an assignment is ()
    gusts += 5;
    assert_eq!(gusts, 5);
    let reset = gusts = 0;
    assert_eq!(reset, ());
    assert_eq!((readings, gusts), (0, 0));
}

// Code 2.4.6
fn discards() {
    let (_, humidity) = (21.5, 63);
    println!("humidity: {humidity}%");
    let (station, _, readings) = ("Hilltop", 21.5, 4);
    println!("{station}: {readings} readings");
    let _ = station.to_uppercase();

    // Takeaway 6: a name that starts with _ is a real variable
    let _gust = 38;
    assert_eq!(_gust, 38);
}
