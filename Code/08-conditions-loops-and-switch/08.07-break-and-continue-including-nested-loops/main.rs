// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 8.7.2
fn main() {
    let winds: [i16; 6] = [12, 18, -1, 25, 72, 30];
    for hour in 0..winds.len() {
        let wind = winds[hour];
        match wind {
            ..0 => {
                println!("    hour {hour}: faulty reading, skipped");
                continue;
            }
            60.. => {
                println!("    hour {hour}: storm at {wind} km/h, stopping");
                break;
            }
            _ => println!("    hour {hour}: {wind} km/h"),
        }
    }

    // Watch out: break in a match arm ends the loop
    let mut visited: u8 = 0;
    for hour in 0..winds.len() {
        visited += 1;
        match winds[hour] {
            60.. => break,
            _ => {}
        }
    }
    assert_eq!(visited, 5);
    nested_break();
    nested_continue();
}

// Code 8.7.4
fn nested_break() {
    let days = ["Mon", "Tue", "Wed"];
    let nights: [[i8; 4]; 3] = [[4, 2, 1, 3], [3, 1, -1, 2], [2, -2, 0, 1]];
    let mut frost_day = "none";
    let mut frost_hour: usize = 0;
    'days: for day in 0..days.len() {
        let name = days[day];
        println!("    checking {name}");
        for hour in 0..nights[day].len() {
            if nights[day][hour] < 0 {
                println!("        {name}, hour {hour}: frost, stopping");
                frost_day = name;
                frost_hour = hour;
                break 'days;
            }
        }
    }
    println!("first frost: {frost_day}, hour {frost_hour}");

    // Watch out: a labeled block can give a value; a for loop cannot
    let first_frost = 'search: {
        for day in 0..days.len() {
            for hour in 0..nights[day].len() {
                if nights[day][hour] < 0 {
                    break 'search Some((days[day], hour));
                }
            }
        }
        None
    };
    assert_eq!(first_frost, Some(("Tue", 2)));
}

// Code 8.7.6
fn nested_continue() {
    let days = ["Mon", "Tue", "Wed"];
    let nights: [[i8; 4]; 3] = [[4, 2, 1, 3], [3, 1, -1, 2], [2, -2, 0, 1]];
    'days: for day in 0..days.len() {
        let name = days[day];
        for hour in 0..nights[day].len() {
            if nights[day][hour] < 0 {
                println!("        {name}, hour {hour}: frost, next day");
                continue 'days;
            }
        }
        println!("    {name}: no frost");
    }
}
