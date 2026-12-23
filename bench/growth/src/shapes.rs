// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn rep(head: &str, piece: &str, n: usize, tail: &str) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(head.as_bytes());
    for _ in 0..n { v.extend_from_slice(piece.as_bytes()); }
    v.extend_from_slice(tail.as_bytes());
    v
}

fn numbered(head: &str, pre: &str, post: &str, n: usize, tail: &str) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(head.as_bytes());
    for i in 0..n {
        v.extend_from_slice(pre.as_bytes());
        v.extend_from_slice(format!("{}", i).as_bytes());
        v.extend_from_slice(post.as_bytes());
    }
    v.extend_from_slice(tail.as_bytes());
    v
}

fn nest(open: &str, mid: &str, close: &str, n: usize) -> Vec<u8> {
    let mut v = Vec::new();
    for _ in 0..n { v.extend_from_slice(open.as_bytes()); }
    v.extend_from_slice(mid.as_bytes());
    for _ in 0..n { v.extend_from_slice(close.as_bytes()); }
    v
}

fn series(label: &str, n: usize, build: impl Fn(usize) -> Vec<u8>, parse: fn(&[u8]) -> bool) {
    let mut line = format!("{}|{}", label, n);
    let mut ok = true;
    for k in 0..4 {
        let text = build(n << k);
        let start = Instant::now();
        if !parse(black_box(&text)) { ok = false; }
        let rounds = 1 + 20_000_000 / (start.elapsed().as_nanos() as u64 + 1);
        let mut best = u64::MAX;
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..rounds {
                if !parse(black_box(&text)) { ok = false; }
            }
            best = best.min(start.elapsed().as_nanos() as u64 / rounds);
        }
        line.push_str(&format!("|{}", best));
    }
    println!("{}|{}", line, if ok { "ok" } else { "FAIL" });
}

pub fn all(parse: fn(&[u8]) -> bool) {
    series("many keys", 1024, |n| numbered("{", "\"k", "\":1,", n, "\"z\":1}"), parse);
    series("duplicate keys", 512, |n| rep("{", "\"a\":1,", n, "\"a\":1}"), parse);
    series("deep objects", 2048, |n| nest("{\"a\":", "1", "}", n), parse);
    series("long array", 32768, |n| rep("[", "1,", n, "1]"), parse);
    series("long string", 2097152, |n| rep("\"", "x", n, "\""), parse);
    series("many escapes", 524288, |n| rep("\"", "\\n\\u0061", n, "\""), parse);
}
