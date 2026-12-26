// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 5.13.2
fn main() {
    let city = "東京";

    // as_bytes lends the UTF-8 bytes the string already holds
    let bytes = city.as_bytes();
    println!("{city} as UTF-8: {bytes:?}");
    let byte_count = bytes.len();
    let char_count = city.chars().count();
    println!("{byte_count} bytes for {char_count} characters");

    // from_utf8 checks the bytes and returns a Result
    match std::str::from_utf8(bytes) {
        Ok(text) => println!("decoded: {text}"),
        Err(error) => println!("decode failed: {error}"),
    }

    // Takeaway: no copy; the bytes and the decoded text share one address
    assert_eq!(city.as_ptr(), bytes.as_ptr());
    let decoded = std::str::from_utf8(bytes).unwrap_or("");
    assert_eq!(decoded.as_ptr(), bytes.as_ptr());
    // Watch out: a byte order mark is kept as a character
    let with_bom = std::str::from_utf8(b"\xEF\xBB\xBFRM").unwrap_or("");
    assert_eq!(with_bom.chars().next(), Some('\u{FEFF}'));
    assert_eq!(with_bom.chars().count(), 3);

    broken_bytes();
}

// Code 5.13.4
fn broken_bytes() {
    let bytes = "東京".as_bytes();
    // the first four bytes end in the middle of 京
    let broken = &bytes[0..4];

    match std::str::from_utf8(broken) {
        Ok(text) => println!("strict decode: {text}"),
        Err(error) => {
            let valid_length = error.valid_up_to();
            println!("strict decode failed at byte {valid_length}");
        }
    }
    // from_utf8_lossy puts U+FFFD where the bytes are bad
    let lossy = String::from_utf8_lossy(broken);
    println!("lossy decode: {lossy}");

    // Takeaway: the error's text, and the replacement character
    let message = std::str::from_utf8(broken).err().map(error_text);
    assert_eq!(
        message.as_deref(),
        Some("incomplete utf-8 byte sequence from index 3")
    );
    assert_eq!(lossy, "東\u{FFFD}");
}

fn error_text(error: std::str::Utf8Error) -> String {
    error.to_string()
}
