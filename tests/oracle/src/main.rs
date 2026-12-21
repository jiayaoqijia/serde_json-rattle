// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use serde_json::value::RawValue;
use std::collections::BTreeSet;

fn main() {
    let mut cases = BTreeSet::new();
    for seed in [
        r#"{"a":[true,null,false,{"x":2,"x":""}],"b":[]}"#,
        r#"[0,-0,-0.00,3.14E-2,122e+20,1e10000]"#,
        r#""\uD834\uDD1E\uDEAD\u0000\t\b\f\n\r\/\\\"""#,
        " \n{\r\"δ\": \"🐬,}ßは\", \"\":{}}\t",
    ] {
        for i in 0..seed.len() {
            cases.insert(seed.as_bytes()[..i].to_vec());
            let mut copy = seed.as_bytes().to_vec();
            copy.remove(i);
            cases.insert(copy);
            for c in 0..=255 {
                let mut copy = seed.as_bytes().to_vec();
                copy[i] = c;
                cases.insert(copy);
                let mut copy = seed.as_bytes().to_vec();
                copy.insert(i, c);
                cases.insert(copy);
            }
        }
    }
    for token in ["true", "false", "null", "-0", "1.2", "3e8", "{}", "[]", "\"x\"", ""] {
        for c in 0..=255 {
            let mut bytes = token.as_bytes().to_vec();
            bytes.push(c);
            cases.insert(bytes);
            let mut bytes = token.as_bytes().to_vec();
            bytes.insert(0, c);
            cases.insert(bytes);
        }
    }
    for bad in ["+1", "NaN", "-inf", "0.", "00", "1e", "1e-", "01e0", "True", "/* */0",
                "\u{feff}true", "[]{}", "true false", "{\"x\":1,}", "[1,]", "[-1e+]", "{\"x\":]}"] {
        cases.insert(bad.as_bytes().to_vec());
    }
    for n in 0..4096 {
        let object = format!("{{\"k\":{n},\"v\":[null,-{n}.0e{n},\"\\u{n:04X}\",false]}}");
        cases.insert(format!("\r\n\t {object}\t ").into_bytes());
        cases.insert(format!("[{object},{object}]").into_bytes());
    }
    for n in [1, 2, 3, 10, 63, 127, 128, 129, 256, 1024, 10000] {
        let s = format!("{}0{}", "{\"a\":[".repeat(n), "]}".repeat(n));
        cases.insert(s.as_bytes().to_vec());
        cases.insert(s.as_bytes()[..s.len() - 1].to_vec());
        cases.insert(format!("{}1{}", "[".repeat(n), "]".repeat(n)).into_bytes());
        cases.insert(format!("-{}.0e+{}", "1".repeat(n), "9".repeat(n)).into_bytes());
    }

    let mut out = Vec::new();
    let mut ok = 0;
    for bytes in &cases {
        let value = serde_json::from_slice::<&RawValue>(bytes).ok().map(RawValue::get);
        if let Ok(text) = std::str::from_utf8(bytes) {
            assert_eq!(serde_json::from_str::<&RawValue>(text).ok().map(RawValue::get), value);
        }
        if value.is_some() { ok += 1; }
        let raw = value.unwrap_or("");
        out.extend((bytes.len() as u32).to_le_bytes());
        out.extend((raw.len() as u32).to_le_bytes());
        out.extend(bytes);
        out.extend(raw.as_bytes());
    }
    println!("{} distinct documents, {} accepted, {} rejected", cases.len(), ok, cases.len() - ok);
    std::fs::write(std::env::args_os().nth(1).unwrap(), out).unwrap();
}
