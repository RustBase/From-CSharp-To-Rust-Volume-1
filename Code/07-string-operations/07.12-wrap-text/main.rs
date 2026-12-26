// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.12.2
use textwrap::{Options, WrapAlgorithm};

fn main() {
    let description = "The printer on floor 3 shows a paper jam warning \
        every time someone prints, even though the tray is empty and \
        the cover is closed.";
    let width = 30;

    // FirstFit is the greedy rule: as many words as fit, then a new line
    let options = Options::new(width).wrap_algorithm(WrapAlgorithm::FirstFit);
    let wrapped = textwrap::fill(description, &options);
    println!("wrapped:\n{wrapped}");

    // Takeaway: the width is a usize, and no line is wider than 30
    assert_eq!(wrapped.lines().count(), 5);
    assert!(wrapped.lines().map(str::len).max().unwrap_or(0) <= width);
    let _: usize = width;
    // Watch out: the default algorithm balances lines and moves "a" down
    let balanced = textwrap::fill(description, width);
    assert!(balanced.starts_with("The printer on floor 3 shows\na paper"));
    // Watch out: a hyphen is a break point
    let greedy = Options::new(10).wrap_algorithm(WrapAlgorithm::FirstFit);
    assert_eq!(
        textwrap::fill("a paper-jam warning", &greedy),
        "a paper-\njam\nwarning"
    );
    // Watch out: width counts display columns; each kanji takes two
    assert_eq!(textwrap::core::display_width("修理済み"), 8);
    assert_eq!(
        textwrap::fill("修理 済み 完了", &greedy),
        "修理 済み\n完了"
    );
}
