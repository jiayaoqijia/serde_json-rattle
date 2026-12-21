---
name: serde_json-rattle
description: Validate a complete JSON document with the Rattle RawValue port and use its byte-level contracts in a caller.
license: GPL-3.0-only
---

# Working with raw JSON

Use `serde_json::from_slice` for bytes or `serde_json::from_str` for text. Both functions return a borrowed
`RawValue` or `Error`. Call `get()` to read the original value without its surrounding whitespace.
`is_valid` takes text and reports syntax alone. Keep the input alive while using the result.

1. Start with [the checked caller](../../example/src/main.rt). Match both branches of the result.
2. For byte input, import `IsUtf8`, `accepts` and `trimmed` from `Rattle.serde_json.specs`.
   A successful parse establishes all three. An error excludes simultaneous UTF-8 validity and syntax acceptance.
3. Treat duplicate keys and escaped unpaired surrogates as possible even on success. Do not use this port to
   deserialize a schema, normalize numbers, canonicalize values or sanitize untrusted data.
4. Preserve the contracts when extending the scanner. Compare changed rules with RFC 8259, add cases in
   [the oracle](../../tests/oracle/src/main.rs), regenerate vectors and run the [quickstart](../../README.md#quickstart)
   on x86-64 Linux. A `.dev` run has no proof verdict.

Read [SOUNDNESS.md](../../SOUNDNESS.md) before making claims. This is unaudited research software.
