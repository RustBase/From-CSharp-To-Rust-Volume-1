// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.13.2
use unicode_normalization::{UnicodeNormalization, is_nfc};

fn main() {
    // プ as one code point, and as フ plus a combining mark
    let stored = "プリンター";
    let typed = "フ\u{309A}リンター";

    let same = typed == stored;
    println!("as typed, equal: {}", if same { "yes" } else { "no" });
    // nfc hands out the composed characters; collect gathers them
    let normalized: String = typed.nfc().collect();
    let equal = normalized == stored;
    println!("after NFC, equal: {}", if equal { "yes" } else { "no" });
    let is_composed = is_nfc(typed);
    println!("typed is NFC: {}", if is_composed { "yes" } else { "no" });

    // Watch out: NFD takes プ apart again, and the byte lengths differ
    let decomposed: String = stored.nfd().collect();
    assert_eq!(decomposed, typed);
    assert_eq!((stored.len(), typed.len()), (15, 18));

    graphemes();
}

// Code 7.13.4
use unicode_segmentation::UnicodeSegmentation;

fn graphemes() {
    let word = "フ\u{309A}リンター";
    let family = "👨‍👩‍👧";
    let flag = "🇯🇵";

    // graphemes(true) splits the text into what a reader sees
    let code_points = word.chars().count();
    let word_graphemes = word.graphemes(true).count();
    println!("word: {code_points} code points, {word_graphemes} graphemes");
    let family_units = family.encode_utf16().count();
    let family_graphemes = family.graphemes(true).count();
    println!(
        "family: {family_units} UTF-16 units, {family_graphemes} grapheme"
    );
    let flag_units = flag.encode_utf16().count();
    let flag_graphemes = flag.graphemes(true).count();
    println!("flag: {flag_units} UTF-16 units, {flag_graphemes} grapheme");

    // Takeaway: the family is 5 code points, the flag 2
    assert_eq!((family.chars().count(), flag.chars().count()), (5, 2));
}
