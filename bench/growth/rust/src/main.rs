// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The same shapes as ../src, read by the crate into `serde_json::Value`.
// The crate stops at 128 levels by default, so this driver lifts that limit.
#[path = "../../src/shapes.rs"]
mod shapes;

fn parse(text: &[u8]) -> bool {
    let mut reader = serde_json::Deserializer::from_slice(text);
    reader.disable_recursion_limit();
    let value: Result<serde_json::Value, _> = serde::Deserialize::deserialize(&mut reader);
    match value {
        Ok(v) => {
            // Dropping a deeply nested value recurses, so leave it to the process exit.
            std::mem::forget(v);
            true
        }
        Err(_) => false,
    }
}

fn main() {
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(|| shapes::all(parse))
        .unwrap()
        .join()
        .unwrap();
}
