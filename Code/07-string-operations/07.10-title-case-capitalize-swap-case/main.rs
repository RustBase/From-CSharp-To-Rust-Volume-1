// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.10.2
// first letter up, the rest down
fn capitalize(word: &str) -> String {
    match word.chars().next() {
        Some(first) => {
            let rest = word[first.len_utf8()..].to_lowercase();
            format!("{}{rest}", first.to_uppercase())
        }
        None => String::new(),
    }
}

fn main() {
    let complaint = "PRINTER JAMMED";
    let first_name = "john";

    println!("capitalized: {}", capitalize(complaint));
    println!("capitalized: {}", capitalize(first_name));

    // Watch out: the first letter can grow, ﬁ becomes FI
    assert_eq!(capitalize("ﬁle"), "FIle");
    // Watch out: swap case is a map over the characters
    let swapped: String = "John Smith".chars().map(swap_case).collect();
    assert_eq!(swapped, "jOHN sMITH");

    titles();
}

fn swap_case(character: char) -> String {
    if character.is_uppercase() {
        character.to_lowercase().to_string()
    } else {
        character.to_uppercase().to_string()
    }
}

// Code 7.10.4
// each word in turn; a word in capitals is kept as an acronym
fn title_case(text: &str) -> String {
    let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
    let is_acronym = word == word.to_uppercase();
    let titled = if is_acronym { word.to_string() } else { capitalize(word) };
    if rest.is_empty() {
        return titled;
    }
    format!("{titled} {}", title_case(rest))
}

fn titles() {
    println!("title: {}", title_case("john smith"));
    println!("title: {}", title_case("NASA report"));
    println!("title: {}", title_case("printer on 3階"));

    // Watch out: capitals stay capitals; lowercase it first
    assert_eq!(title_case("PRINTER JAMMED"), "PRINTER JAMMED");
    assert_eq!(title_case(&"PRINTER JAMMED".to_lowercase()), "Printer Jammed");
    // Watch out: title_case splits on spaces only
    assert_eq!(title_case("john\tsmith"), "John\tsmith");
}
