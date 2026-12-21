# Scope of the proof

## Contracts

The [library](serde_json/src/lib.rt) has no caller precondition on its inputs. In particular, `from_slice` must
handle arbitrary bytes. `IsUtf8` is the standard library's predicate over byte lists. `accepts` is the
[scanner](serde_json/specs/Lib.antt) starting in lexical mode zero, document state zero and with an empty stack.
The scanner alone operates on bytes. It assumes that a separate check rules out malformed UTF-8.

- On `Ok(raw)`, `from_slice` establishes both predicates and the relation `trimmed input raw`.
- On `Err`, it excludes their conjunction. Thus every input satisfying both predicates must succeed.
- `from_str` has the analogous two branches for syntax on a value that is already text.
- `is_valid` on text agrees with `accepts`. `get` returns exactly the bytes that model the borrowed value.

The result model is a list of bytes. It abstracts over memory addresses. The signature ties the returned
reference to the input lifetime. The [example](example/src/main.rt) combines the contracts for `from_slice`
and `get` into the success and failure conditions of a caller that returns an optional string.

## From the loop to the model

The [invariant](serde_json/proofs/Invariants.antt) equates two decisions. Scanning the unprocessed suffix from
the current lexical mode, grammar state and stack gives the same Boolean as scanning the entire original input
from the initial configuration. One iteration consumes one byte, then applies `lex` and `advance`.
Each helper has an exact postcondition. The empty suffix checks both a complete token and a complete document.

The [lemmas](serde_json/specs/Laws.antt) prove by induction that leading JSON whitespace preserves acceptance
and that no suffix can repair lexical state 99. The latter gives a separate proof for an opening quote followed
by the invalid escape `\x` and any remaining input.

## Review against the grammar

These correspondences with [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html) were reviewed by hand.
The model is an executable state machine. The proofs do not derive it from the RFC's ABNF.

| Rule | Model and review |
|:--|:--|
| Sections 2–3 | Only space, tab, CR and LF are silent between tokens. The final state requires exactly one value. Literal tails check lower-case spelling byte by byte. |
| Sections 4–5 | Opening a container saves the parent's continuation. A key must be a string. A colon introduces a member value. After a comma neither array nor object can close immediately. |
| Section 6 | Zero and nonzero integer states differ. A minus, decimal point, exponent marker or exponent sign cannot end a token. Fractions and exponents each require digits. |
| Sections 7–8 | Quotes and backslashes have dedicated states. Unescaped bytes below 32 fail. Each Unicode escape consumes four hex digits. Escaped surrogate pairs are never decoded. |
| Section 8.1 | The byte API validates UTF-8 before scanning. A leading byte order mark is rejected. |

The scanner reports a scalar to the grammar at its first byte. It checks the remainder before it can finish.
When a number ends, the byte ending it must itself be valid punctuation or whitespace. A nested value saves
the continuation for a complete value, including an error continuation if the parent prohibited a value there.
The implementation continues reading after an error. A malformed document can therefore still allocate memory.

Trimming uses `Trims is_whitespace` from Rattle's standard library. This is a Unicode whitespace relation.
Validation happens before trimming. By inspection, valid outer whitespace can only be JSON whitespace.
We have no separate theorem equating the two trim relations on this domain.

## Comparison and assumptions

The comparison targets the `raw_value` path of
[serde_json 1.0.157](https://github.com/serde-rs/json/blob/fb0e0849a5f39efdf2847519d762fd130ec9f290/src/de.rs).
It checks acceptance and raw bytes. It neither proves universal agreement nor compares detailed diagnostics.
Duplicate names and escaped lone surrogates are possible. Success says nothing about a particular consumer's
ability to represent a name, string or number.

The proof relies on AnTT, Rattle's translation, standard library contracts, compiler, runtime and hardware.
It assumes adequate memory and stack. It gives no quantitative resource bound. No safety guarantee covers
printing, test and timing drivers, or the upstream Rust crate. Only a normal successful build counts.
