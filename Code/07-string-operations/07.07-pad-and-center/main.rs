// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.7.2
fn main() {
    let ticket_id = "TCK-00042";
    let status = "open";
    println!("pad right: [{ticket_id:.<12}]");
    println!("pad left: [{status:>8}]");
    println!("center: [{status:^10}]");
    let in_progress = "対応中";
    println!("pad left: [{in_progress:>8}]");
    let padded: String = format!("{status:>8}");
    println!("as text: [{padded}]");

    // Watch out: Rust counts 𠮷 as one char, C# as two units
    assert_eq!(format!("{:>4}", "𠮷"), "   𠮷");
    // Watch out: a width never shortens; a precision cuts
    assert_eq!(format!("{ticket_id:>4}"), "TCK-00042");
    assert_eq!(format!("{ticket_id:>6.3}"), "   TCK");
    assert_eq!(format!("{:.3}", "TC"), "TC");
    // Watch out: a pattern fill comes from repeat
    assert_eq!(format!("{}{status}", "-=".repeat(2)), "-=-=open");
    width_from_a_variable();
}

// Code 7.7.4
fn width_from_a_variable() {
    let status = "open";
    let width: usize = 12;
    println!("stars: [{status:*^width$}]");
}
