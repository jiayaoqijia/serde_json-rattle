// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Generate typed expectations and compact bytes using serde_json::Value.
//! preserve_order keeps the first slot occupied by a key. The last value wins.
//! RawValue lets us recover the original token at each numeric leaf.
use serde_json::{from_slice, from_str, to_vec, value::RawValue, Value};
use std::collections::{BTreeMap, BTreeSet};

fn size(out: &mut Vec<u8>, n: usize) {
    out.extend(u32::try_from(n).unwrap().to_le_bytes());
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    size(out, bytes.len());
    out.extend(bytes);
}

#[derive(Default)]
struct Expected {
    compact: Vec<u8>,
    events: Vec<u8>,
}

impl Expected {
    fn text(&mut self, tag: u8, s: &str) {
        self.events.push(tag);
        field(&mut self.events, s.as_bytes());
        self.compact.extend(to_vec(s).unwrap());
    }

    fn number(&mut self, token: &str) {
        self.events.push(b'#');
        field(&mut self.events, token.as_bytes());
        self.compact.extend(token.as_bytes());
    }

    fn value(&mut self, value: &Value, raw: &RawValue) {
        match value {
            Value::Null | Value::Bool(_) => {
                let token = to_vec(value).unwrap();
                self.events.push(token[0]);
                self.compact.extend(token);
            }
            Value::Number(n) => {
                let token = raw.get();
                // Every integer represented exactly by Rust must agree byte for byte.
                // Rust parses -0 as a floating-point value and may round large integers.
                if n.is_i64() || n.is_u64() {
                    assert_eq!(token, n.to_string());
                }
                self.number(token);
            }
            Value::String(s) => self.text(b's', s),
            Value::Array(items) => {
                let tokens: Vec<&RawValue> = from_str(raw.get()).unwrap();
                assert_eq!(items.len(), tokens.len());
                self.events.push(b'[');
                self.compact.push(b'[');
                for (i, (item, token)) in items.iter().zip(tokens).enumerate() {
                    if i != 0 {
                        self.compact.push(b',');
                        self.events.push(b',');
                    }
                    self.value(item, token);
                }
                self.events.push(b']');
                self.compact.push(b']');
            }
            Value::Object(items) => {
                let tokens: BTreeMap<String, &RawValue> = from_str(raw.get()).unwrap();
                assert_eq!(items.len(), tokens.len());
                self.events.push(b'{');
                self.compact.push(b'{');
                for (i, (key, item)) in items.iter().enumerate() {
                    if i != 0 {
                        self.compact.push(b',');
                        self.events.push(b',');
                    }
                    self.text(b'k', key);
                    self.compact.push(b':');
                    self.events.push(b':');
                    self.value(item, tokens[key]);
                }
                self.events.push(b'}');
                self.compact.push(b'}');
            }
        }
    }
}

#[derive(Default)]
struct Corpus {
    data: Vec<u8>,
    counts: [usize; 5],
}

impl Corpus {
    fn record(&mut self, status: usize, input: &[u8], expected: Expected) {
        self.counts[status] += 1;
        self.data.push(status as u8);
        field(&mut self.data, input);
        if status != 0 {
            field(&mut self.data, &expected.compact);
            field(&mut self.data, &expected.events);
        }
    }

    fn compare(&mut self, bytes: &[u8]) {
        let mut expected = Expected::default();
        match from_slice::<Value>(bytes) {
            Err(err) => {
                // Never silently convert a Rust limit into a rejection expectation.
                assert!(!err.to_string().contains("number out of range"));
                assert!(!err.to_string().contains("recursion limit"));
                self.record(0, bytes, expected);
            }
            Ok(value) => {
                let raw: &RawValue = from_slice(bytes).unwrap();
                expected.value(&value, raw);
                assert_eq!(from_slice::<Value>(&expected.compact).unwrap(), value);
                let status = if expected.compact == to_vec(&value).unwrap() { 1 } else { 2 };
                self.record(status, bytes, expected);
            }
        }
    }

    // These documents are deliberately outside the default Value parser's
    // range or recursion limit. Check syntax with Rust RawValue and construct
    // the expected data directly from the known number or singleton shape.
    fn large_number(&mut self, token: &str) {
        assert!(from_str::<Value>(token).unwrap_err().to_string().contains("number out of range"));
        assert_eq!(from_str::<&RawValue>(token).unwrap().get(), token);
        let mut expected = Expected::default();
        expected.number(token);
        self.record(3, token.as_bytes(), expected);
    }

    fn deep(&mut self, depth: usize) {
        let mut expected = Expected::default();
        let mut input = String::new();
        for i in 0..depth {
            if i % 2 == 0 {
                input.push('[');
                expected.events.push(b'[');
            } else {
                input.push_str("{\"a\":");
                expected.events.extend(b"{k");
                field(&mut expected.events, b"a");
                expected.events.push(b':');
            }
        }
        input.push_str("true");
        expected.events.push(b't');
        for i in (0..depth).rev() {
            let end = if i % 2 == 0 { ']' } else { '}' };
            input.push(end);
            expected.events.push(end as u8);
        }
        assert!(from_str::<Value>(&input).unwrap_err().to_string().contains("recursion limit"));
        assert_eq!(from_str::<&RawValue>(&input).unwrap().get(), input);
        expected.compact.extend(input.as_bytes());
        self.record(4, input.as_bytes(), expected);
        // Missing final bracket remains a grammar error even without a depth limit.
        let truncated = &input.as_bytes()[..input.len() - 1];
        assert!(from_slice::<&RawValue>(truncated).is_err());
        self.record(0, truncated, Expected::default());
    }
}

fn cases() -> BTreeSet<Vec<u8>> {
    let mut cases = BTreeSet::new();
    for seed in [
        r#"{"b":1,"a":[null,true,false],"b":{"c":"x"}}"#,
        r#"["\uD834\uDD1E","\b\n\u0000",1.20E-3,{}]"#,
        r#"{"\u0061":0,"a":"👁","é":"東京"}"#,
        " \n\t [0, -1, 12.0, \"\"]\r\n",
    ] {
        let src = seed.as_bytes();
        cases.insert(src.to_vec());
        for i in 0..src.len() {
            cases.insert(src[..i].to_vec());
            let mut removed = src.to_vec();
            removed.remove(i);
            cases.insert(removed);
            for b in 0..=255 {
                let mut replaced = src.to_vec();
                replaced[i] = b;
                cases.insert(replaced);
                let mut inserted = src.to_vec();
                inserted.insert(i, b);
                cases.insert(inserted);
            }
        }
    }
    for input in [
        "",
        " ",
        "null",
        "false",
        "true",
        "{}",
        "[]",
        "0",
        "-0",
        "1.000",
        "10E+0001",
        "1e-10000",
        "-9223372036854775808",
        "-9223372036854775809",
        "9223372036854775807",
        "9223372036854775808",
        "18446744073709551615",
        "18446744073709551616",
        "9007199254740993",
        "-0.000e+0",
        "1.23456789012345678901234567890123456789",
        "1.7976931348623157e308",
        "4.94e-324",
        "+1",
        "NaN",
        "inf",
        "01",
        "-01",
        "1.",
        ".1",
        "1e",
        "1e-",
        "true null",
        "truefalse",
        "// n\n1",
        "[0,]",
        "{\"a\":0,}",
        r#"{"x":1,"\u0078":"last","y":[]}"#,
        r#"{"a":"\uD800","a":2}"#,
        r#"{"b":{"c":1},"a":0,"\u0062":[3,2,1]}"#,
        r#"{"\uD800":1}"#,
        r#"{"\uDC00":2}"#,
        r#"{"🐬":1,"z":2,"\uD83D\uDC2C":3}"#,
        r#"{"\u0000":"x","":"", "x":null}"#,
        r#"{"é":true,"e\u0301":false}"#,
        r#""\uDC00\uD800""#,
        r#""\uD800\uD800""#,
        r#""\uDBFF\uE000""#,
        r#""\uD800x\uDC00""#,
        r#""\uD800\\uDC00""#,
        r#""\b\f\n\r\t\"\\\/""#,
        r#""\u0000\u001b\u007f""#,
        "\u{feff}true",
    ] {
        cases.insert(input.as_bytes().to_vec());
    }
    // All 65,536 UTF-16 code units, including every isolated surrogate.
    for n in 0..=65535 {
        cases.insert(format!(r#""\u{n:04X}""#).into_bytes());
    }
    for n in 0..1024 {
        let hi = 0xd800 + n;
        for lo in [0xdc00, 0xdc00 + n, 0xdfff] {
            cases.insert(format!(r#""\u{hi:04x}\u{lo:04X}""#).into_bytes());
        }
    }
    for n in 0..4096 {
        cases.insert(
            format!(
                r#"{{"z":{{"drop":1}},"x":[{n},-0.00E+02,"\u{n:04X}",true,null],"\u007a":{{"k":-{n}}}}}"#
            )
            .into_bytes(),
        );
        cases.insert(format!(r#"[{{"a":"\u{n:04X}","b":{n},"\u0061":{n}.100}},[],{{}}]"#).into_bytes());
    }
    for depth in [1, 2, 15, 16, 31, 32, 63, 64, 126, 127] {
        cases.insert(format!("{}0{}", "[".repeat(depth), "]".repeat(depth)).into_bytes());
        cases.insert(format!("{}0{}", "{\"a\":".repeat(depth), "}".repeat(depth)).into_bytes());
    }
    cases
}

fn main() {
    let mut corpus = Corpus::default();
    for input in cases() {
        corpus.compare(&input);
    }
    for token in ["1e400", "-1.234E+99999", &"9".repeat(4096)] {
        corpus.large_number(token);
    }
    for n in [128, 129, 256, 1024, 4096] {
        corpus.deep(n);
    }
    let [rejected, same, lexical, wide, deep] = corpus.counts;
    println!(
        "{} cases, {rejected} rejected, {same} matching Rust bytes, {lexical} number spellings, \
              {wide} outside Rust numeric range, {deep} beyond Rust depth",
        corpus.counts.iter().sum::<usize>()
    );
    std::fs::write(std::env::args_os().nth(1).unwrap(), corpus.data).unwrap();
}
