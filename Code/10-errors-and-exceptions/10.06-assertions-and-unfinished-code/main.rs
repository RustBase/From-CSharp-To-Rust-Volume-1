// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Code 10.6.2
fn check_timeout(timeout: u8) -> u8 {
    assert!(timeout < 60, "timeout must be under a minute");
    timeout
}

fn check_retries(retries: u8) -> u8 {
    debug_assert!(retries <= 5, "retries must be at most 5");
    retries
}

fn timeout_label(timeout: u8) -> &'static str {
    match check_timeout(timeout) {
        0 => "no timeout",
        1..=59 => "under a minute",
        _ => unreachable!("check_timeout allows only values under 60"),
    }
}

fn main() {
    let timeout = check_timeout(30);
    println!("timeout: {timeout} seconds, {}", timeout_label(timeout));
    let retries = check_retries(3);
    println!("retries: {retries}");

    // Watch out: this is a debug build, so debug_assert! runs here
    assert!(cfg!(debug_assertions));
    assert_eq!(panic_message(|| { check_retries(9); }), "retries must be at most 5");
    // Watch out: assert_eq! prints both values
    let both = panic_message(|| {
        let timeout_from_file: u8 = 90;
        assert_eq!(timeout_from_file, 30, "the timeout from the file");
    });
    let expected = "assertion `left == right` failed: the timeout from the file\n  \
                    left: 90\n right: 30";
    assert_eq!(both, expected);
    // Watch out: the panic messages name the macro's meaning
    let todo_text = panic_message(|| { tls_certificate(); });
    assert_eq!(todo_text, "not yet implemented: load the TLS certificate");
    let proxy_text = panic_message(|| { proxy_url(); });
    assert_eq!(proxy_text, "not implemented: this server never uses a proxy");
    let unreachable_text = panic_message(|| { unreachable!(); });
    assert_eq!(unreachable_text, "internal error: entered unreachable code");
    assert_eq!(panic_message(|| { check_timeout(90); }), "timeout must be under a minute");
}

// Code 10.6.3
// shown in the recipe; it panics if run
fn tls_certificate() -> String {
    todo!("load the TLS certificate")
}

#[allow(dead_code)]
fn unfinished() {
    let certificate = tls_certificate();
    println!("certificate: {certificate}");
}

// Check: unimplemented! for a feature that will never come
fn proxy_url() -> String {
    unimplemented!("this server never uses a proxy")
}

// Check: run a function that panics, silence the report, return the message
fn panic_message(work: fn()) -> String {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(work);
    std::panic::set_hook(hook);
    let payload = result.unwrap_err();
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    payload.downcast_ref::<&str>().unwrap().to_string()
}
