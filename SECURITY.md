# Security

This library is unaudited research software. Keep it out of production.

Report security issues through [private reporting](https://github.com/jiayaoqijia/serde_json-rattle/security/advisories/new).
Include a minimal synthetic document, compiler and project revisions, expected behavior and observed behavior.
Remove credentials, private data and live service details. Keep sensitive reports out of public issues.

Limit input bytes, nesting, object width, elapsed time and memory. The owned reader allocates
token payloads. Resolving duplicate object names scans subsequent members and may rebuild the
sequence many times. Wide objects can require quadratic work and repeated duplicate replacement
can take cubic time. There is no application-specific limit. Use isolation for untrusted data.

The owned reader uses the final value for a repeated decoded key, retaining its first position.
Check for conflicts before relying on an object for policy decisions if peers use a different
duplicate rule. Apply application-specific number bounds. A legal number may exceed machine types.
Avoid using a reserialized value as a substitute for the original signed bytes.

A valid raw document can contain conflicting duplicate keys, isolated surrogate escapes or numbers outside the range
of a downstream reader. The bytes returned by `get` may still contain sensitive information. Avoid logging them.
Apply resource limits before parsing. The raw parser scans the complete input, even after an error, and uses heap
memory in proportion to nesting depth. Resource exhaustion can abort a process.

Review [SOUNDNESS.md](SOUNDNESS.md) for the trust boundary. For a concern involving the upstream Rust crate,
use [its security policy](https://github.com/serde-rs/json/security/policy).
