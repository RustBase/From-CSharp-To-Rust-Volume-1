// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.6.2
fn main() {
    let status = "Open";
    println!("status: {}", status.to_lowercase());
    let field = "priority";
    println!("field: {}", field.to_uppercase());
    let city = "東京";
    println!("city: {}", city.to_uppercase());
    let wide = "ＯＰＥＮ";
    println!("full-width: {}", wide.to_lowercase());

    // Watch out: the ligature ﬁ becomes two letters
    assert_eq!("ﬁle".to_uppercase(), "FILE");
    assert_eq!("ﬁle".chars().count(), 3);
    // Watch out: no culture, so i is I everywhere
    assert_eq!("i".to_uppercase(), "I");
    ascii_only();
    ascii_compare();
    unicode_compare();
}

// Code 7.6.4
fn ascii_only() {
    let server = "ﬁle server";
    println!("ASCII only: {}", server.to_ascii_uppercase());

    // Takeaway: to_ascii_uppercase leaves full-width letters alone
    assert_eq!("ｏｐｅｎ".to_ascii_uppercase(), "ｏｐｅｎ");
}

// Code 7.6.6
fn ascii_compare() {
    let typed = "OPEN";
    let stored = "open";
    let same = typed.eq_ignore_ascii_case(stored);
    let word = if same { "same" } else { "different" };
    println!("{typed} vs {stored}: {word}");

    // Watch out: eq_ignore_ascii_case leaves full-width letters alone
    assert!(!"ＯＰＥＮ".eq_ignore_ascii_case("ｏｐｅｎ"));
}

// Code 7.6.8
fn unicode_compare() {
    let typed = "ＯＰＥＮ";
    let stored = "ｏｐｅｎ";
    let same = typed.to_lowercase() == stored.to_lowercase();
    let word = if same { "same" } else { "different" };
    println!("{typed} vs {stored}: {word}");
}
