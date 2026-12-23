// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the owned reader on n, 2n, 4n and 8n copies of one shape, best of 7.
// The Rust driver in rust/ builds the same inputs.
mod shapes;

fn parse(text: &[u8]) -> bool {
    json_value::from_slice(text).is_some()
}

fn main() {
    shapes::all(parse);
}
