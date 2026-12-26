// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.4.2
fn main() {
    let path = r"C:\badges\meetup\42.txt";
    println!("path: {path}");
    // Takeaway: the same text as the escaped literal
    assert_eq!(path, "C:\\badges\\meetup\\42.txt");
    quotes();
    lines();
}

// Code 5.4.4
fn quotes() {
    let quoted = r#"Badge for "Mary""#;
    println!("quoted: {quoted}");
    let json = r#"{"event": "Rust Meetup", "badge": 42}"#;
    println!("json: {json}");
    // Watch out: "# inside the text needs one more # on each side
    let colors = r##"{"badge": "#E34F26"}"##;
    assert_eq!(colors, "{\"badge\": \"#E34F26\"}");
}

// Code 5.4.6
fn lines() {
    let template = r#"Name: "Mary Smith"
City: "東京""#;
    println!("template:\n{template}");
    let line = "Mary Smith, \
                東京";
    println!("line: {line}");
    let card = "Name: \"Mary Smith\"\n\
                City: \"東京\"";
    println!("same text: {}", if card == template { "yes" } else { "no" });

    // Watch out: Rust never removes indentation
    let indented = r#"
        Name: "Mary Smith"
        "#;
    assert_eq!(indented, "\n        Name: \"Mary Smith\"\n        ");
    // Watch out: a raw string has no escapes
    assert_eq!(r"Mary\nSmith".len(), 11);
}
