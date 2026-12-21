// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use serde_json::{from_slice, from_str, is_valid};

fn number(data: &[u8], from: usize) -> usize {
    data[from] as usize + data[from + 1] as usize * 256
        + data[from + 2] as usize * 65536 + data[from + 3] as usize * 16777216
}

fn main() {
    assert!(from_str(" \t-0.20E+000\r\n").unwrap().get() == "-0.20E+000");
    assert!(from_str("\"\\uD800\"").is_ok());
    assert!(from_str(" {\"x\":1,\"x\":2} ").is_ok());
    assert!(from_slice(b"\"\xed\xa0\x80\"").is_err());
    for bad in ["", " ", "+1", "01", "1E-", "-.2", "[1,]", "true null", "\"\\x20\"", "\u{a0}[]"] {
        assert!(!is_valid(bad));
    }
    let file = std::env::args().nth(1).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let mut passed = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        let size = number(&bytes, pos);
        let length = number(&bytes, pos + 4);
        pos += 8;
        let input = &bytes[pos..pos + size];
        pos += size;
        let expected = &bytes[pos..pos + length];
        pos += length;
        let parsed = from_slice(input);
        assert!(parsed.is_ok() == (length != 0));
        if let Ok(raw) = parsed {
            assert!(raw.get().as_bytes() == expected);
        }
        if let Ok(text) = std::str::from_utf8(input) {
            assert!(is_valid(text) == (length != 0));
            let parsed = from_str(text);
            assert!(parsed.is_ok() == (length != 0));
            if let Ok(raw) = parsed {
                assert!(raw.get().as_bytes() == expected);
            }
        }
        passed += 1;
    }
    assert!(passed == 92458);
    println!("vector_test: {} passed, 0 failed", passed);
}
