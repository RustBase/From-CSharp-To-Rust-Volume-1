// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.2.2
use std::any::type_name_of_val;

fn main() {
    let spaces = "   ";
    println!("indent text: [{spaces}]");
    // a new variable with the same name and a new type
    let spaces = spaces.len();
    println!("indent: {spaces} spaces");

    // Takeaway 2: the new spaces is a usize
    assert_eq!(type_name_of_val(&spaces), "usize");
    assert_eq!(spaces, 3);

    // Takeaway 3: two names keep both values
    let indent = "   ";
    let indent_width = indent.len();
    assert_eq!((indent, indent_width), ("   ", 3));

    // Watch out: a shadow inside an inner block ends with the block
    let readings = 4;
    {
        let readings = "four";
        assert_eq!(readings, "four");
    }
    assert_eq!(readings, 4);

    // Watch out: shadowing can take mut away
    let mut humidity = 60;
    humidity = humidity + 3;
    let humidity = humidity;
    assert_eq!(humidity, 63);
}
