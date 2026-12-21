// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(text: &str, rounds: u64) {
    let mut best = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(crate::parse(black_box(text)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns/parse", text.len(), best / rounds);
}

pub fn all() {
    measure("null", 100000);
    measure(" {\"price\":1.20e+2,\"paid\":false}\n", 30000);
    let mut many = String::from("[0");
    for _ in 0..128 { many.push_str(",{\"n\":-14.2,\"x\":\"\\u26A1\"}"); }
    many.push(']');
    measure(many.as_str(), 1000);
}
