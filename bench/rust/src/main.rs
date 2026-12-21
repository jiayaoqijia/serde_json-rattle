// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only
#[path = "../../src/times.rs"]
mod times;
fn main() {
    times::all();
}

fn parse(text: &str) -> &str {
    serde_json::from_str::<&serde_json::value::RawValue>(text).unwrap().get()
}
