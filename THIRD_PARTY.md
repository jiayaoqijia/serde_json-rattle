# Sources and licenses

This project uses GPL-3.0-only for its Rattle library, proofs, tests and documentation.

- [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html) by Tim Bray is the reference for JSON syntax.
  The specification here models the grammar independently. No RFC text or corpus is bundled.
- [serde_json 1.0.157](https://crates.io/crates/serde_json/1.0.157) supplies the reference API and comparison parser.
  The Rust drivers fetch it through Cargo with `raw_value` enabled. The owned oracle also enables `preserve_order`. It is licensed under
  [MIT](licenses/serde_json/LICENSE-MIT) or [Apache-2.0](licenses/serde_json/LICENSE-APACHE).
  The archive SHA-256 is `debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc`.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies under the licenses in their repository.
