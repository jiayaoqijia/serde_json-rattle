// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use json_value::{from_slice, from_str, to_vec, Value};
use json_view::{root, Kind};

fn field<'a>(data: &'a [u8], pos: &mut usize) -> &'a [u8] {
    let i = *pos;
    let len = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
    *pos += 4 + len;
    &data[i + 4..*pos]
}

// The oracle tags keys, strings and numbers separately. Other events encode
// null, booleans and the complete sequence of structural punctuation.
fn matches(value: &Value, events: &[u8]) -> bool {
    let tokens = value.tokens();
    let mut pos = 0;
    for i in 0..tokens.len() {
        if pos == events.len() {
            return false;
        }
        let tag = events[pos];
        pos += 1;
        let (actual, bytes) = &tokens[i];
        if tag == b's' || tag == b'k' {
            let is_key = i + 1 < tokens.len() && tokens[i + 1].0 == b':';
            if *actual != b'"' || is_key != (tag == b'k') {
                return false;
            }
            if bytes.as_slice() != field(events, &mut pos) {
                return false;
            }
        } else if tag == b'#' {
            if *actual != b'0' || bytes.as_slice() != field(events, &mut pos) {
                return false;
            }
        } else if *actual != tag || !bytes.is_empty() {
            return false;
        }
    }
    pos == events.len()
}

fn token_checks() {
    use json_value::from_tokens;
    assert!(from_tokens(Vec::new()).is_none());
    assert!(from_tokens(vec![(b'n', b"ull".to_vec())]).is_none());
    assert!(from_tokens(vec![(b'?', Vec::new())]).is_none());
    assert!(from_tokens(vec![(b'0', b"00".to_vec())]).is_none());
    assert!(from_tokens(vec![(b'0', b"1".to_vec()), (b'0', b"2".to_vec())]).is_none());
    assert!(from_tokens(vec![(b'[', Vec::new()), (b'}', Vec::new())]).is_none());
    assert!(from_tokens(vec![(b'"', vec![0xed, 0xa0, 0x80])]).is_none());
    // Malformed UTF-8 must be rejected before a duplicate overwrites it.
    assert!(from_tokens(vec![
        (b'{', Vec::new()),
        (b'"', b"x".to_vec()),
        (b':', Vec::new()),
        (b'"', vec![0xff]),
        (b',', Vec::new()),
        (b'"', b"x".to_vec()),
        (b':', Vec::new()),
        (b'n', Vec::new()),
        (b'}', Vec::new()),
    ])
    .is_none());
    let v = from_tokens(vec![(b'"', b"\0\n\"".to_vec())]).unwrap();
    assert!(to_vec(&v).as_slice() == b"\"\\u0000\\n\\\"\"");

    // Reaching the final sibling must skip the whole nested value.
    let mut tokens = Vec::new();
    tokens.push((b'[', Vec::new()));
    for _ in 0..10000 {
        tokens.push((b'[', Vec::new()));
    }
    tokens.push((b'f', Vec::new()));
    for _ in 0..10000 {
        tokens.push((b']', Vec::new()));
    }
    tokens.push((b',', Vec::new()));
    tokens.push((b'n', Vec::new()));
    tokens.push((b']', Vec::new()));
    let v = from_tokens(tokens).unwrap();
    let list = root(&v);
    assert!(list.index(1).unwrap().is_null());
    let mut first = list.index(0).unwrap();
    for _ in 0..10000 {
        first = first.index(0).unwrap();
    }
    assert!(first.as_bool() == Some(false));
}

fn view_checks() {
    // Feature-specific private markers in Rust are ordinary object keys here.
    let private = from_str(r#"{"$serde_json::private::RawValue":"true","$serde_json::private::Number":1}"#)
        .unwrap();
    assert!(root(&private).get("$serde_json::private::RawValue").unwrap().as_str() == Some("true"));
    assert!(root(&private).get("$serde_json::private::Number").unwrap().as_i64() == Some(1));
    let v =
        from_str(r#"{"a":false,"z":{},"\u0061":[null,{"\uD83D\uDC2C":"\n\u0000"},true],"":[[]]}"#).unwrap();
    let object = root(&v);
    assert!(object.kind() == Kind::Object && object.len() == Some(3));
    assert!(object.index(0).is_none() && object.get("A").is_none());
    let mut entries = object.children();
    assert!(entries.next().unwrap().0 == Some("a"));
    assert!(entries.next().unwrap().0 == Some("z"));
    assert!(entries.next().unwrap().0 == Some(""));
    assert!(entries.next().is_none() && entries.next().is_none());
    let list = object.get("a").unwrap();
    assert!(list.kind() == Kind::Array && list.len() == Some(3));
    assert!(list.get("0").is_none() && list.index(usize::MAX).is_none());
    assert!(list.index(0).unwrap().is_null());
    assert!(list.index(1).unwrap().get("🐬").unwrap().as_str() == Some("\n\0"));
    assert!(list.index(2).unwrap().as_bool() == Some(true));
    assert!(list.index(3).is_none() && object.get("z").unwrap().len() == Some(0));
    assert!(object.get("").unwrap().index(0).unwrap().len() == Some(0));

    // Replacement must not move a key or merge equal names in separate objects.
    let repeated =
        from_str(r#"{"a":{"id":1},"b":[{"a":1,"a":2}],"a":[0],"c":"},]","\u0061":{"x":1,"x":2}}"#).unwrap();
    assert!(to_vec(&repeated).as_slice() == br#"{"a":{"x":2},"b":[{"a":2}],"c":"},]"}"#);
    let repeated_root = root(&repeated);
    assert!(repeated_root.get("b").unwrap().index(0).unwrap().get("a").unwrap().as_i64() == Some(2));
    assert!(repeated_root.get("c").unwrap().as_str() == Some("},]"));

    let nums =
        from_str("[-9223372036854775808,18446744073709551615,18446744073709551616,-0,1.20E+000,1e400]")
            .unwrap();
    let numbers = root(&nums);
    assert!(numbers.index(0).unwrap().as_i64() == Some(i64::MIN));
    assert!(numbers.index(1).unwrap().as_u64() == Some(u64::MAX));
    assert!(numbers.index(1).unwrap().as_i64().is_none());
    assert!(numbers.index(2).unwrap().as_u64().is_none());
    assert!(numbers.index(3).unwrap().as_i64() == Some(0));
    assert!(numbers.index(3).unwrap().as_u64().is_none());
    let decimal = numbers.index(4).unwrap();
    assert!(decimal.as_number_str() == Some("1.20E+000") && decimal.as_i64().is_none());
    assert!(decimal.len().is_none() && decimal.children().next().is_none());
    assert!(decimal.as_str().is_none() && decimal.as_bool().is_none());
    assert!(numbers.index(5).unwrap().as_number_str() == Some("1e400"));
}

fn check(input: &[u8], compact: &[u8], events: &[u8], case: usize) {
    let accepted = !events.is_empty();
    let parsed = from_slice(input);
    if parsed.is_some() != accepted {
        eprintln!("Decision mismatch in case {} with {} input bytes", case, input.len());
        std::process::exit(1);
    }
    if let Some(value) = parsed {
        if !matches(&value, events) {
            eprintln!("Decoded token mismatch in case {}", case);
            std::process::exit(1);
        }
        let written = to_vec(&value);
        if written.as_slice() != compact {
            eprintln!("Writer mismatch in case {}", case);
            std::process::exit(1);
        }
        let again = from_slice(&written).unwrap();
        assert!(matches(&again, events));
        assert!(to_vec(&again).as_slice() == compact);
    }
    if let Ok(text) = std::str::from_utf8(input) {
        let parsed = from_str(text);
        assert!(parsed.is_some() == accepted);
        if let Some(value) = parsed {
            assert!(matches(&value, events));
        }
    }
}

fn main() {
    token_checks();
    view_checks();
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut counts = [0usize; 5];
    let mut passed = 0;
    let mut pos = 0;
    while pos < data.len() {
        let status = data[pos] as usize;
        pos += 1;
        let input = field(&data, &mut pos);
        if status == 0 {
            check(input, &[], &[], passed + 1);
        } else {
            let compact = field(&data, &mut pos);
            let events = field(&data, &mut pos);
            assert!(!events.is_empty() && !compact.is_empty());
            check(input, compact, events, passed + 1);
        }
        counts[status] += 1;
        passed += 1;
    }
    assert!(counts == [69985, 70497, 9599, 3, 5]);
    println!("values_test: {} passed, 0 failed", passed);
}
