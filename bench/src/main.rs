// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only
mod times;
fn main() {
    times::all();
}

fn parse(text: &str) -> &str {
    serde_json::from_str(text).unwrap().get()
}
