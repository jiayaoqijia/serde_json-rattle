# Contributing

For sensitive reports use the [private channel](SECURITY.md). Use synthetic examples in issues.

1. Identify the rule in [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html) and the relevant model transition.
2. Cover the change with a small example and add a differential case. Update the vector count after regeneration.
3. Preserve all caller guarantees. Update the loop invariant or state the required lemma for any new transition.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Report the full build exit status and both comparison counts and the readback result.
   A trial target cannot establish a proof verdict.
5. Include both benchmark drivers for a performance change. Keep timing results separate from proof claims.

Submit changes under GPL-3.0-only. Credit third-party material and include its license.
