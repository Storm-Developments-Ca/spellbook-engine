// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

/// Why a document was refused, and where its offending tag starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What went wrong.
    pub kind: ErrorKind,
    /// 1-based line.
    pub line: usize,
    /// 1-based column, counted in characters.
    pub column: usize,
}

/// Every way a document can be refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// A `{~` with no `~}` after it.
    UnclosedTag,
    /// A `{~~}` with no block open.
    StrayClose,
    /// A block opened and never closed with `{~~}`.
    UnclosedBlock {
        /// The block left open.
        name: String,
    },
    /// A block with a body opened inside another block.
    NestedBlock {
        /// The block already open.
        outer: String,
        /// The block opened inside it.
        inner: String,
    },
    /// A tag with no block name.
    MissingName,
    /// A character that fits no attribute form.
    UnexpectedCharacter {
        /// The character found.
        found: char,
    },
    /// A `key=` with nothing after it.
    MissingValue {
        /// The attribute left without a value.
        key: String,
    },
    /// A quoted value with no closing quote.
    UnterminatedValue {
        /// The attribute whose value never closes.
        key: String,
    },
}

impl Error {
    pub(crate) fn at(src: &str, offset: usize, kind: ErrorKind) -> Self {
        let before = &src[..offset];
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        Self {
            kind,
            line: before.matches('\n').count() + 1,
            column: before[line_start..].chars().count() + 1,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}: ", self.line, self.column)?;
        match &self.kind {
            ErrorKind::UnclosedTag => f.write_str("`{~` is never closed with `~}`"),
            ErrorKind::StrayClose => f.write_str("`{~~}` closes nothing: no block is open"),
            ErrorKind::UnclosedBlock { name } => {
                write!(f, "block `{name}` is never closed with `{{~~}}`")
            }
            ErrorKind::NestedBlock { outer, inner } => write!(
                f,
                "block `{inner}` opens inside `{outer}`: only a self-closing block may sit inside a block"
            ),
            ErrorKind::MissingName => f.write_str("tag has no block name"),
            ErrorKind::UnexpectedCharacter { found } => {
                write!(f, "unexpected `{found}` in a tag")
            }
            ErrorKind::MissingValue { key } => write!(f, "attribute `{key}` has no value"),
            ErrorKind::UnterminatedValue { key } => {
                write!(f, "value of `{key}` has no closing quote")
            }
        }
    }
}

impl std::error::Error for Error {}
