// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 7.5.2
fn main() {
    let status_line = "status:open";
    // match: Rust's switch expression with patterns (section 8.2)
    match status_line.split_once(':') {
        Some((key, value)) => println!("{key} = {value}"),
        None => println!("no separator in {status_line}"),
    }
    let city_line = "city:東京";
    match city_line.split_once(':') {
        Some((key, value)) => println!("{key} = {value}"),
        None => println!("no separator in {city_line}"),
    }

    // Watch out: the halves are not trimmed, and an empty half is still Some
    assert_eq!("status : open".split_once(':'), Some(("status ", " open")));
    assert_eq!("status:".split_once(':'), Some(("status", "")));
    with_default();
    either_end();
}

// Code 7.5.4
fn with_default() {
    let setting = "priority=7";
    let (name, level) = setting.split_once('=').unwrap_or((setting, ""));
    println!("{name} -> [{level}]");
    let flag = "verbose";
    let (name, level) = flag.split_once('=').unwrap_or((flag, ""));
    println!("{name} -> [{level}]");
}

// Code 7.5.6
fn either_end() {
    let queue = "queue:it:printers";
    let (head, rest) = queue.split_once(':').unwrap_or((queue, ""));
    println!("split once: {head} | {rest}");
    let (path, last) = queue.rsplit_once(':').unwrap_or(("", queue));
    println!("split at last: {path} | {last}");
    let bare = "open";
    if bare.split_once(':').is_none() {
        println!("no separator in {bare}");
    }
}
