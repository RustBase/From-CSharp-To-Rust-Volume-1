// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 2.6.2
fn main() {
    let station = "Hilltop";
    let readings = 4;
    let note = String::from("Mary: calm morning");
    println!("note: {note}");
    // released now
    drop(note);
    println!("report: {station}, {readings} readings");

    // Watch out: an inner block releases its values at the closing brace
    {
        let draft = String::from("Mary: wind rising");
        assert_eq!(draft.len(), 17);
    }

    // Watch out: let _ = keeps the value with its owner
    let kept = String::from("Mary: dry");
    let _ = kept;
    assert_eq!(kept, "Mary: dry");
}
