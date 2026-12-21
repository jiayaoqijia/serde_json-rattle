# Security

This library is unaudited research software. Keep it out of production.

Report security issues through [private reporting](https://github.com/jiayaoqijia/serde_json-rattle/security/advisories/new).
Include a minimal synthetic document, compiler and project revisions, expected behavior and observed behavior.
Remove credentials, private data and live service details. Keep sensitive reports out of public issues.

A valid document can contain conflicting duplicate keys, isolated surrogate escapes or numbers outside the range
of a downstream reader. The bytes returned by `get` may still contain sensitive information. Avoid logging them.
Apply resource limits before parsing. The parser scans the complete input, even after an error, and uses heap
memory in proportion to nesting depth. Resource exhaustion can abort a process.

Review [SOUNDNESS.md](SOUNDNESS.md) for the trust boundary. For a concern involving the upstream Rust crate,
use [its security policy](https://github.com/serde-rs/json/security/policy).
