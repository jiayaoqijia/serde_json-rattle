// Copyright 2026 The serde_json-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Borrow decoded JSON values without copying subtrees. Navigation scans over
//! skipped siblings using the flat token stream, with constant auxiliary space.
//! These accessors are tested separately from the parser and writer proofs.

use json_value::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

/// A position in an immutable Value. All borrowed strings live as long as
/// the source value, including those obtained through a temporary View.
#[derive(Clone, Copy)]
pub struct View<'a> {
    tokens: &'a [(u8, Vec<u8>)],
    start: usize,
}

pub fn root(value: &Value) -> View<'_> {
    View { tokens: value.tokens(), start: 0 }
}

impl<'a> View<'a> {
    pub fn kind(&self) -> Kind {
        match self.tokens[self.start].0 {
            b'n' => Kind::Null,
            b't' | b'f' => Kind::Bool,
            b'0' => Kind::Number,
            b'"' => Kind::String,
            b'[' => Kind::Array,
            b'{' => Kind::Object,
            _ => unreachable!(),
        }
    }

    pub fn is_null(&self) -> bool {
        self.tokens[self.start].0 == b'n'
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self.tokens[self.start].0 {
            b't' => Some(true),
            b'f' => Some(false),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&'a str> {
        if self.kind() != Kind::String {
            return None;
        }
        std::str::from_utf8(&self.tokens[self.start].1).ok()
    }

    /// The original number spelling, including the sign and exponent.
    pub fn as_number_str(&self) -> Option<&'a str> {
        if self.kind() != Kind::Number {
            return None;
        }
        std::str::from_utf8(&self.tokens[self.start].1).ok()
    }

    /// A plain integer in the signed 64-bit range. Fractions and exponents
    /// return None even when they denote a mathematical integer.
    pub fn as_i64(&self) -> Option<i64> {
        self.as_number_str()?.parse::<i64>().ok()
    }

    /// A plain unsigned integer through u64::MAX. A minus sign excludes -0.
    pub fn as_u64(&self) -> Option<u64> {
        self.as_number_str()?.parse::<u64>().ok()
    }

    /// Look up a decoded object key. Missing keys and non-objects return None.
    pub fn get(&self, key: &str) -> Option<View<'a>> {
        if self.kind() != Kind::Object {
            return None;
        }
        for (name, value) in self.children() {
            if name == Some(key) {
                return Some(value);
            }
        }
        None
    }

    /// Look up a zero-based array index. Out-of-range indices and non-arrays return None.
    pub fn index(&self, index: usize) -> Option<View<'a>> {
        if self.kind() != Kind::Array {
            return None;
        }
        self.children().nth(index).map(|entry| entry.1)
    }

    /// Number of immediate children, or None for a scalar.
    pub fn len(&self) -> Option<usize> {
        match self.kind() {
            Kind::Object | Kind::Array => Some(self.children().count()),
            _ => None,
        }
    }

    /// Object entries have a decoded key. Array elements have no key.
    /// Scalars produce an empty iterator.
    pub fn children(&self) -> Children<'a> {
        let end = match self.kind() {
            Kind::Object => b'}',
            Kind::Array => b']',
            _ => 0,
        };
        Children { tokens: self.tokens, at: self.start + 1, end, yielded: false }
    }
}

pub struct Children<'a> {
    tokens: &'a [(u8, Vec<u8>)],
    at: usize,
    end: u8,
    yielded: bool,
}

// A scalar occupies one token. Container tokens are balanced by construction.
// Structural characters inside strings live in payloads, never in the tags.
fn skip(tokens: &[(u8, Vec<u8>)], mut at: usize) -> usize {
    let mut depth = 0usize;
    loop {
        let tag = tokens[at].0;
        at += 1;
        match tag {
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return at;
        }
    }
}

impl<'a> Iterator for Children<'a> {
    type Item = (Option<&'a str>, View<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.end == 0 {
            return None;
        }
        // Delay the scan until the caller asks for another child. Descending
        // directly through a chain of first children visits each opener once.
        if self.yielded {
            self.at = skip(self.tokens, self.at);
            if self.tokens[self.at].0 == b',' {
                self.at += 1;
            }
        }
        if self.tokens[self.at].0 == self.end {
            self.end = 0;
            return None;
        }
        let name = if self.end == b'}' {
            let key = std::str::from_utf8(&self.tokens[self.at].1).unwrap();
            self.at += 2;
            Some(key)
        } else {
            None
        };
        self.yielded = true;
        Some((name, View { tokens: self.tokens, start: self.at }))
    }
}
