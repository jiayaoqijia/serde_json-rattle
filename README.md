<p align="center"><img src="docs/logo.svg" width="112" alt="A check between JSON braces" /></p>
<h1 align="center">serde_json-rattle</h1>
<p align="center"><strong>Check one JSON document and borrow its original spelling</strong><br />
The raw value parser from <a href="https://docs.rs/serde_json/1.0.157/serde_json/value/struct.RawValue.html">serde_json
1.0.157</a>, rewritten in <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/scanner-proved-18634b" alt="Scanner proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/Rust%20comparisons-92458-255da3" alt="92,458 comparisons" /></a>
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

The number `1.20e+2` keeps its trailing zero, lower-case `e` and explicit plus sign. The parser checks the entire
document and lends the caller a slice. Only whitespace outside the value disappears.

```rust
let text = validated(b"  {\"price\":1.20e+2,\"paid\":false}\n").unwrap();
assert!(text == "{\"price\":1.20e+2,\"paid\":false}");
assert!(validated(b"[true,]").is_none());
```

The [checked caller](example/src/main.rt) implements `validated` with `from_slice` and `RawValue::get`.

| Evidence | Scope |
|:--|:--|
| Proved | Acceptance and rejection against a byte scanner, UTF-8 validation and a trim relation for the result |
| Tested | Rust agrees on 92,458 distinct inputs, including the returned bytes on every success |
| Reviewed by hand | Correspondence between the scanner and [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html) |

## Features

- Accept strings, numbers, booleans, null, arrays and objects at the root.
- Reject malformed UTF-8, trailing content, incomplete numbers, invalid escapes and mismatched containers.
- Preserve whitespace inside the value, the order of object members, duplicate keys and every escape.
- Track nesting with a vector. No recursive calls or fixed parser depth limit are needed.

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
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/json.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/json.bin"
```

Look for a zero build exit, `{"price":1.20e+2,"paid":false}` and `vector_test: 92458 passed, 0 failed`.

## Formal verification

A successful parse establishes three facts about the input. It is well-formed UTF-8, the entire document
satisfies the [syntax model](serde_json/specs/Lib.antt), and trimming the input gives the returned bytes.

```mermaid
flowchart LR
    x["Bytes"] --> u{"UTF-8?"}
    u -->|Yes| s{"One complete value?"}
    u -->|No| e["Error"]
    s -->|No| e
    s -->|Yes| t["Trim outer whitespace"]
    t --> y["Borrowed raw value"]
    style y fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

### What is proved

- For arbitrary bytes, `from_slice` succeeds exactly when UTF-8 validation and the scanner both succeed.
- For text, `is_valid` and `from_str` agree with the same scanner. `get` returns the modeled bytes unchanged.
- The [loop invariant](serde_json/proofs/Invariants.antt) preserves the decision over every remaining suffix.
- The [lemmas](serde_json/specs/Laws.antt) show that prefixing JSON whitespace preserves the decision.
  No suffix can rescue an invalid lexical state. For example, a string starting with `"\x` always fails.
- The [example](example/src/main.rt) checks the success and error branches of a caller.

### What the proofs rest on

The scanner models the grammar as transitions over bytes. Its correspondence with the RFC was checked by hand.
Trimming uses the standard library's Unicode whitespace relation after syntax checking. The proof assumes
adequate resources and the Rattle toolchain. See [SOUNDNESS.md](SOUNDNESS.md) for details.

### What it took

The library has 168 lines of implementation, 30 of contracts, 89 of model definitions and 31 of proofs.
Counts exclude blank lines, comments, examples and test drivers. The proof count includes the separate lemmas.

## Design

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

| Call | Result |
|:--|:--|
| `from_slice(&[u8])` | `Result<RawValue<'_>, Error>`, including UTF-8 validation |
| `from_str(&str)` | `Result<RawValue<'_>, Error>` on text |
| `RawValue::get(&self)` | An `&str` borrowed from the original document |
| `is_valid(&str)` | Boolean syntax decision, a convenience function in this port |

## What is missing

These functions specialize the Rust crate's generic entry points to a borrowed `RawValue`. There is one error
type without locations. There is no typed Serde deserialization, `Value` tree, serializer, stream reader, number
conversion, string decoding or duplicate-key check. The port gives no guarantee of universal Rust equivalence.

For a separate parser and serializer see
[rattle-seeds/json](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/json).

## AI skill

The [skill](skills/serde_json-rattle/SKILL.md) explains how to use the contracts in a caller.
The [plugin](.claude-plugin/plugin.json) packages it for Claude Code.

## Layout

| Path | Contents |
|:--|:--|
| [serde_json/src](serde_json/src) | Scanner, public API and contracts |
| [serde_json/specs](serde_json/specs) | Recognition rules and independent lemmas |
| [serde_json/proofs](serde_json/proofs) | Loop invariant and tactics |
| [tests](tests) | Rust vector generator and Rattle comparison driver |
| [bench](bench) | Shared timing loop with separate entry points |

## Tests

The [Rust generator](tests/oracle/src/main.rs) calls `serde_json::from_slice::<&RawValue>` on each document
and compares `from_str` where UTF-8 permits. The [Rattle driver](tests/vector_test/src/main.rs) checks the
decision and exact spelling. Of 92,458 unique inputs, 14,962 passed syntax and UTF-8 checks and 77,496 failed.

The corpus includes every byte inserted and substituted at each position of four seed documents, truncated
prefixes, single-byte deletions, generated objects, large exponents and up to 20,000 nested containers.
Extra assertions cover isolated surrogate escapes, duplicate keys and non-JSON whitespace.

### Planted bugs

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

## FAQ

**Does success mean every reader can decode the value?** No. A syntactically valid number can overflow a
particular reader. The escape `\uDEAD` is legal in the grammar but denotes an isolated surrogate when alone.

**Why keep the original text?** A caller can pass the value on without rounding numbers or rewriting escapes.
Different spellings of the same value still have different bytes.

## Security

Limit input size and memory. The parser scans the whole document, including the suffix of invalid input.
Read the [security policy](SECURITY.md) and [proof boundary](SOUNDNESS.md) before experimenting.

[RustSec](https://rustsec.org/packages/serde_json.html) lists advisories involving deserialization from a map
(RUSTSEC-2026-0649), the recursive `Value` representation (RUSTSEC-2026-0650) and boolean map-key errors
(RUSTSEC-2026-0659). Those APIs are outside this port. Its proofs make no claim about the upstream crate.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please include build status, comparison counts and synthetic examples.

## License and credits

[GPL-3.0-only](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for the Rust crate, the standard and the toolchain.
