<p align="center"><img src="docs/logo.svg" width="112" alt="A check between JSON braces" /></p>
<h1 align="center">serde_json-rattle</h1>
<p align="center"><strong>Read and write JSON with a checked value round trip</strong><br />
Numbers retain their spelling. The last value wins for a repeated object key.<br />
No typed Serde integration or streaming. Navigation is tested. Each object's keys are resolved in one pass.</p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/value_readback-proved-18634b" alt="Value readback proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/value_cases-150089-255da3" alt="150,089 value cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

`"a"` and `"\u0061"` name the same field. The reader decodes both keys, keeps the last value
at the first key's position and preserves the exact spelling of the number.

```rust
use json_value::{from_slice, to_vec};
use json_view::root;

let v = from_slice(br#"{"a":1,"paid":false,"\u0061":1.20e+2}"#).unwrap();
assert!(root(&v).get("a").unwrap().as_number_str() == Some("1.20e+2"));
assert!(to_vec(&v).as_slice() == br#"{"a":1.20e+2,"paid":false}"#);
```

The owned reader rejects a lone surrogate such as `"\uDEAD"`. The original borrowed
`serde_json::RawValue` still accepts it as a syntactically legal escape and returns the original text.

| Evidence | Scope |
|:--|:--|
| Proved | Reading the compact output of every owned `Value` recovers that value, including all nested keys, strings and number spellings. |
| Proved | Acceptance and rejection against the owned and borrowed models. |
| Tested | Typed navigation, conversion of integer lexemes and comparison with Rust `serde_json` 1.0.157. |
| Reviewed by hand | Correspondence to [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html) and the crate's duplicate handling. |

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you already built this revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/serde_json-rattle.git
cd serde_json-rattle
bazel build //...
bazel run //example
bazel run //tests/readback
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/json.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/json.bin"
(cd tests/values_oracle && cargo run --release -- ../vectors/values.bin)
bazel run //tests/values_test -- "$PWD/tests/vectors/values.bin"
```

Expect the build to exit with status zero. The examples print `{"price":1.20e+2,"paid":false}` and
`value readback passed`. The drivers report 92,458 raw and 150,089 owned cases with zero failures.

## Formal verification

The [checked caller](tests/readback/src/main.rt) takes any owned value, calls the writer and
passes the bytes to the reader. Its only possible result is `Some` of the original value.

```rust
#[total]
pub fn readback(value: &Value) -> Option<Value>
    ensures { result ≡ Some value.now }
{
    let bytes = to_vec(value);
    from_slice(&bytes)
}
```

```mermaid
flowchart LR
    A["Owned value"] --> B["Compact bytes"]
    B --> C["Decoded tokens"]
    C --> D["Owned value"]
    A -. "same keys, order and payloads" .-> D
```

### What is proved

- The [token proof](json_codec/specs/Laws.antt) recovers every legal sequence of decoded tokens.
  It combines [quoted strings](json_text/specs/Laws.antt), including escapes and surrogate pairs,
  with [numbers](json_number/specs/Laws.antt) and structural punctuation.
- The [object proof](json_object/specs/Laws.antt) shows that applying duplicate resolution again
  leaves its result unchanged. The [value proof](json_value/specs/Lib.antt) combines this fact with
  the token proof. The writer takes no caller preconditions.
- The fast [duplicate resolution](json_object/src/lib.rt) is proved equal to the step-by-step
  [definition](json_object/specs/Lib.antt), which the contracts still name.
- The reverse direction can change the input bytes. Whitespace, string escapes and redundant
  members can all disappear. Raw JSON callers can keep the original spelling instead.

The borrowed API keeps its existing guarantees.

- For arbitrary bytes, `from_slice` succeeds exactly when UTF-8 validation and the scanner both succeed.
- For text, `is_valid` and `from_str` agree with the same scanner. `get` returns the modeled bytes unchanged.
- The [loop invariant](serde_json/proofs/Invariants.antt) preserves the decision over every remaining suffix.
- The [lemmas](serde_json/specs/Laws.antt) show that prefixing JSON whitespace preserves the decision.
  No suffix can rescue an invalid lexical state. For example, a string starting with `"\x` always fails.
- The [example](example/src/main.rt) checks the success and error branches of a caller.

### What the proofs rest on

The raw scanner models the grammar as transitions over bytes. Its correspondence with the RFC was checked by hand.
The borrowed API uses the standard library's Unicode whitespace relation to trim after syntax checking. The proof assumes
adequate resources and the Rattle toolchain. See [SOUNDNESS.md](SOUNDNESS.md) for details.

### What is only tested

The [view API](json_view/src/lib.rs) locates subtrees and performs integer conversions.
The comparison with Rust exercises a finite corpus. No theorem equates the whole implementation
to Rust or the English RFC.

## Design

Owned values store tokens in document order. Opening and closing punctuation delimit subtrees.
The writer walks the list once, and a view skips over a nested child with a depth counter.
The reader checks syntax and UTF-8 before resolving duplicates, so an invalid overwritten value
still fails. It checks the final representation again before constructing an immutable value.

Duplicate resolution first scans the tokens once from right to left. It keeps a set of the keys seen at each open
level, so it costs O(n log n). Most documents have no repeated key, and the scan then proves that resolution leaves
them unchanged. Otherwise a reader walks the document once. Each object keeps its members in first insertion order
and finds a repeated key in a `BTreeMap` from key to position. The later value replaces the earlier one in place.

### Raw document scanner

In `[{"k":1},2]`, the closing brace must resume the array after its first element. Opening the object saves
that continuation. Popping it makes a comma or closing bracket legal. A comma then requires another value.

```mermaid
flowchart LR
    b["Next byte"] --> l["Lexer"]
    l -->|Token starts| g["Grammar"]
    l -->|Inside a token| b
    g -->|Open| p["Save continuation"]
    g -->|Close| q["Resume parent"]
    p --> b
    q --> b
    g -->|End of input| a{"Token complete, document done and stack empty?"}
```

The lexer announces a scalar at its first byte. It still has to finish the token. For instance, the first
digit of `1e+` satisfies the grammar's demand for a value, but the exponent still needs a digit at EOF.

## API

Use `//json_value:json_value` and `//json_view:json_view` for owned documents.

| Call | Result |
|:--|:--|
| `json_value::from_slice(bytes)`, `json_value::from_str(text)` | `Option<Value>` for one complete document |
| `json_value::to_vec(&value)` | Compact JSON as an owned byte vector |
| `json_value::from_tokens(tokens)` | Validate and normalize a constructed sequence |
| `value.tokens()` | Borrow all tokens in document order |
| `json_view::root(&value)` | Borrow the root. Use `get(key)` or `index(i)` to descend. |
| `view.children()` | Iterate immediate children with an optional key |
| `view.kind()`, `is_null()`, `as_bool()`, `as_str()`, `as_number_str()` | Inspect the value and borrow string or numeric text |
| `view.as_i64()`, `as_u64()` | Checked plain integer conversion. Fractions and exponents return `None`. |

A token is `(u8, Vec<u8>)`. A double quote tag holds decoded UTF-8. The ASCII digit `0` tag
holds an entire number spelling. Structural punctuation and the initial letters `t`, `f` and `n`
have empty payloads. Include commas and colons when constructing a value with `from_tokens`.

Use `//serde_json:serde_json` for the borrowed API below.

| Call | Result |
|:--|:--|
| `from_slice(&[u8])` | `Result<RawValue<'_>, Error>`, including UTF-8 validation |
| `from_str(&str)` | `Result<RawValue<'_>, Error>` on text |
| `RawValue::get(&self)` | An `&str` borrowed from the original document |
| `is_valid(&str)` | Boolean syntax decision, a convenience function in this port |

## What is missing

No schema-driven Serde traits, streaming, pretty printing, floating-point conversion or error locations.
Duplicate names follow the crate's last-value rule. The owned reader retains first insertion order
like the crate's `preserve_order` feature. The crate defaults to sorted keys. Exact number spellings
can exceed another reader's magnitude or precision limits. In a document that repeats a key, each object
copies its members once more, so nested content is copied once for each object round it: 46 kB, a list of 20,000 numbers
inside 1,000 objects, took 0.55 s, and 3.6 ms when no key was repeated. A document that repeats a key and nests deeper
than 1,024 levels falls back to the slow step-by-step resolution: 8 kB with a key 1,000 times took 0.1 s. The crate
stops at 128 levels by default. So limit the length of a document from strangers, and its nesting.

For a separate parser and serializer see
[rattle-seeds/json](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/json).

## AI skill

The [skill](skills/serde_json-rattle/SKILL.md) explains how to use the contracts in a caller.
The [plugin](.claude-plugin/plugin.json) packages it for Claude Code.

## Layout

| Path | Contents |
|:--|:--|
| [json_value](json_value) | Owned values, constructors, compact writer and readback proof |
| [json_view](json_view) | Borrowed typed navigation |
| [json_codec](json_codec) | Token encoding and decoding |
| [json_text](json_text), [json_number](json_number) | Strings, escapes and exact numeric syntax |
| [json_shape](json_shape), [json_object](json_object) | Document validation and duplicate resolution |
| [serde_json/src](serde_json/src) | Scanner, public API and contracts |
| [serde_json/specs](serde_json/specs) | Recognition rules and independent lemmas |
| [serde_json/proofs](serde_json/proofs) | Loop invariant and tactics |
| [tests](tests) | Rust vector generator and Rattle comparison driver |
| [bench](bench) | Shared timing loop with separate entry points, and the [growth](bench/growth) drivers |

## Tests

The [owned oracle](tests/values_oracle/src/main.rs) compares decoded events and expected output
with the [driver](tests/values_test/src/main.rs). It uses Rust `Value` with `preserve_order`
and `RawValue` for the original number tokens.

| Cases | Expected outcome |
|--:|:--|
| 69,985 | Rejection, including truncated deep documents |
| 70,497 | Identical compact output to Rust |
| 9,599 | Same decoded Rust value with the original number spelling preserved |
| 3 | Accepted number outside Rust's default numeric range |
| 5 | Accepted nesting above Rust's default depth limit, through 4,096 levels |

### Raw comparison

The [Rust generator](tests/oracle/src/main.rs) calls `serde_json::from_slice::<&RawValue>` on each document
and compares `from_str` where UTF-8 permits. The [Rattle driver](tests/vector_test/src/main.rs) checks the
decision and exact spelling. Of 92,458 unique inputs, 14,962 passed syntax and UTF-8 checks and 77,496 failed.

The corpus includes every byte inserted and substituted at each position of four seed documents, truncated
prefixes, single-byte deletions, generated objects, large exponents and up to 20,000 nested containers.
Extra assertions cover isolated surrogate escapes, duplicate keys and non-JSON whitespace.

### Planted bugs

New checks deliberately broke the number and string readers. Incorrect surrogate handling and
incorrect number boundaries left open proof goals. The examples below cover the original scanner.

All 13 independent changes to the implementation left open contract goals. The unchanged and restored sources
built successfully. The tests above ran on the unchanged code.

| Area | Deliberate errors |
|:--|:--|
| Characters | Exclude `9` from digits, accept vertical tab instead of tab, allow control byte 31 in strings |
| Escapes | Treat `G` as hex, require three hex digits instead of four |
| Tokens | Misspell `false`, allow a digit after zero, finish an exponent at its sign |
| Containers | Allow a scalar other than a string as a key, accept an array trailing comma, save the wrong parent |
| Document | Accept the initial state at EOF, return outer whitespace |

## Benchmarks

These measurements cover the original raw reader only.

Best of nine runs in nanoseconds per successful `from_str` and `get` call on an x86-64 Linux guest
with an Intel Xeon at 2.20 GHz. Rattle used O3. Rust 1.97.1 used release mode, LTO and one codegen unit.
Both [drivers](bench) use the same timing loop. Lower is faster.

| Document | Bytes | Rattle | Rust | Rust + AVX2 |
|:--|--:|--:|--:|--:|
| `null` | 4 | 34 | 19 | 19 |
| Price object | 32 | 184 | 130 | 130 |
| Array with 128 objects | 3,203 | 15,617 | 18,469 | 18,895 |

Rattle took longer on the two short values and less time on the array in this run.
These timings exclude byte input conversion. They say little about other document shapes.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

### Growth

Each row times `json_value::from_slice` on one shape at n, 2n and 4n copies, best of three runs of the best of seven.
The ratio is the 4n time over the 2n time, so 2.0 means linear. The [crate](bench/growth/rust) reads the same inputs
into `serde_json::Value` with its depth limit lifted. Both ran pinned to one core of the machine above, with `taskset -c
30`, while other jobs ran. `/proc/loadavg` read 7.80 at the start and 2.75 at the end.

| Shape | n | n (ms) | 2n (ms) | 4n (ms) | Ratio | Crate ratio |
|:--|--:|--:|--:|--:|--:|--:|
| Many keys, `{"k0":1,...}` | 1,024 keys | 0.38 | 0.76 | 1.47 | 1.94 | 2.12 |
| Duplicate keys, `{"a":1,"a":1,...}` | 512 keys | 0.11 | 0.21 | 0.43 | 2.02 | 1.96 |
| Deep objects, `{"a":{"a":...1}}` | 2,048 levels | 0.39 | 0.78 | 1.52 | 1.95 | 1.98 |
| Long array, `[1,1,...]` | 32,768 items | 3.66 | 7.35 | 15.96 | 2.17 | 1.97 |
| Long string | 2 MiB | 5.69 | 11.42 | 22.36 | 1.96 | 2.12 |
| Many escapes, `"\n\u0061..."` | 512 Ki pairs | 15.37 | 30.71 | 61.03 | 1.99 | 2.04 |

Before this change the first three rows had a ratio of 4. With 1,024 keys the reader took 10.3 ms, with 512 duplicate
keys 11.8 ms and with 2,048 levels 30.7 ms.

```bash
bazel run //bench/growth
(cd bench/growth/rust && cargo run --release)
```

## FAQ

**Does raw syntax success mean every reader can decode the value?** No. A syntactically valid number can overflow a
particular reader. The escape `\uDEAD` is legal in the grammar but denotes an isolated surrogate when alone.

**Why keep the original text?** A caller can pass the value on without rounding numbers or rewriting escapes.
Different spellings of the same value still have different bytes.

## Security

Limit input size and memory. The raw scanner consumes the complete input even after a syntax error.
Read the [security policy](SECURITY.md) and [proof boundary](SOUNDNESS.md) before experimenting.

[RustSec](https://rustsec.org/packages/serde_json.html) lists advisories involving deserialization from a map
(RUSTSEC-2026-0649), the recursive `Value` representation (RUSTSEC-2026-0650) and boolean map-key errors
(RUSTSEC-2026-0659). Those APIs are outside this port. Its proofs make no claim about the upstream crate.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please include build status, comparison counts and synthetic examples.

## License and credits

[GPL-3.0-only](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for the Rust crate, the standard and the toolchain.
