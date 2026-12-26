// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 4.1.2
fn main() {
    // the app's status, and whether a signature is required
    let delivered = false;
    let signed_for = true;
    // no safe place named; the scanner logged the parcel at the door
    let has_safe_place = false;
    let scanned_at_door = true;

    // && never reads has_safe_place, because !signed_for is false
    let can_leave = !signed_for && has_safe_place;
    let leave_word = if can_leave { "yes" } else { "no" };
    println!("leave at the door: {leave_word}");
    let another_attempt = !delivered && !can_leave;
    let attempt_word = if another_attempt { "yes" } else { "no" };
    println!("needs another attempt: {attempt_word}");
    // ^ is true when exactly one side is true
    let records_disagree = scanned_at_door ^ delivered;
    let disagree_word = if records_disagree { "yes" } else { "no" };
    println!("scanner and app disagree: {disagree_word}");

    // Takeaway: ^ on two bools is the same test as !=
    assert_eq!(records_disagree, scanned_at_door != delivered);
    assert!(!can_leave && another_attempt);
    // Watch out: && skips the right side, & runs it
    let mut checks: u8 = 0;
    let short = delivered && {
        checks += 1;
        signed_for
    };
    assert_eq!((short, checks), (false, 0));
    let full = delivered & {
        checks += 1;
        signed_for
    };
    assert_eq!((full, checks), (false, 1));
    // Watch out: & binds tighter than == in Rust
    let precedence = delivered & signed_for == false;
    assert!(precedence);
    // Watch out: ! on an integer flips its bits
    assert_eq!(!0_u8, 255);
    // Watch out: Option<bool> has no &, decide first with unwrap_or
    let paid: Option<bool> = Some(true);
    let insured: Option<bool> = None;
    assert!(!(paid.unwrap_or(false) && insured.unwrap_or(false)));

    flags();
}

// Code 4.1.4
fn flags() {
    let delivered = false;
    let signed_for = true;
    let records_disagree = true;

    // |= folds a condition into a flag; & runs both of its sides
    let mut review = false;
    review |= records_disagree;
    review |= signed_for & !delivered;
    let review_word = if review { "yes" } else { "no" };
    println!("flag for review: {review_word}");

    // Takeaway: the flag is true
    assert!(review);
}
