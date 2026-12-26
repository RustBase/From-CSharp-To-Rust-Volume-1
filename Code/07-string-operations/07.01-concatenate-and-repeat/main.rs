// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.1.2
fn main() {
    let ticket_id = "TCK-00042";
    let subject = "Printer on floor 3 not working";
    let heading = ticket_id.to_string() + ": " + subject;
    println!("heading: {heading}");

    // Takeaway: the &str values are still there after +
    assert_eq!(ticket_id, "TCK-00042");
    with_format();
    step_by_step();
    repeat();
}

// Code 7.1.4
fn with_format() {
    let ticket_id = "TCK-00042";
    let status = "open";
    let summary = format!("[{status}] {ticket_id}");
    println!("summary: {summary}");
}

// Code 7.1.6
fn step_by_step() {
    let ticket_id = "TCK-00042";
    let status = "open";
    let mut log_line = String::from(ticket_id);
    log_line.push_str(" | ");
    log_line += status;
    println!("log: {log_line}");
}

// Code 7.1.8
fn repeat() {
    let title = "TCK-00042: open";
    let rule = "-".repeat(title.len());
    println!("title: {title}");
    println!("rule:  {rule}");
    let pattern = "=-".repeat(10);
    println!("pattern: {pattern}");

    // Watch out: len() counts bytes, chars().count() counts characters
    let inquiry = "問い合わせ";
    assert_eq!("-".repeat(inquiry.len()).len(), 15);
    assert_eq!("-".repeat(inquiry.chars().count()), "-----");
    // Takeaway: a count of zero gives an empty String
    assert_eq!("-".repeat(0), "");
}
