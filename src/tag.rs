// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::{Attr, Error, ErrorKind};

/// One `{~ ... ~}` tag, read from the source.
pub(crate) enum Tag<'a> {
    /// `{~~}`
    Close,
    /// `{~ name ... ~}`: a body follows.
    Open(Head<'a>),
    /// `{~ name ... /~}`: no body.
    SelfClosing(Head<'a>),
}

pub(crate) struct Head<'a> {
    pub(crate) name: &'a str,
    pub(crate) attrs: Vec<Attr<'a>>,
}

/// Read the tag whose `{~` sits at `at`. Returns it and the offset just past it.
pub(crate) fn read_tag(src: &str, at: usize) -> Result<(Tag<'_>, usize), Error> {
    if src[at..].starts_with("{~~}") {
        return Ok((Tag::Close, at + 4));
    }
    let mut cur = Cursor { src, pos: at + 2 };
    cur.skip_whitespace();
    let name = cur.take_while(is_word);
    if name.is_empty() {
        return Err(Error::at(src, at, ErrorKind::MissingName));
    }

    let mut attrs = Vec::new();
    loop {
        let spaced = !cur.take_while(char::is_whitespace).is_empty();
        if cur.eat("/~}") {
            return Ok((Tag::SelfClosing(Head { name, attrs }), cur.pos));
        }
        if cur.eat("~}") {
            return Ok((Tag::Open(Head { name, attrs }), cur.pos));
        }
        let Some(next) = cur.peek() else {
            return Err(Error::at(src, at, ErrorKind::UnclosedTag));
        };
        // Each attribute stands apart: `.a.b` and `k="v"x` are refused.
        if !spaced {
            let kind = ErrorKind::UnexpectedCharacter { found: next };
            return Err(Error::at(src, cur.pos, kind));
        }
        attrs.push(cur.attr(next)?);
    }
}

struct Cursor<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn eat(&mut self, token: &str) -> bool {
        let found = self.rest().starts_with(token);
        if found {
            self.pos += token.len();
        }
        found
    }

    fn skip_whitespace(&mut self) {
        self.take_while(char::is_whitespace);
    }

    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
        let start = self.pos;
        while let Some(c) = self.peek().filter(|c| keep(*c)) {
            self.pos += c.len_utf8();
        }
        &self.src[start..self.pos]
    }

    fn fail(&self, at: usize, kind: ErrorKind) -> Error {
        Error::at(self.src, at, kind)
    }

    /// One attribute, chosen by its first character.
    fn attr(&mut self, first: char) -> Result<Attr<'a>, Error> {
        let start = self.pos;
        let unexpected = ErrorKind::UnexpectedCharacter { found: first };
        match first {
            '.' | '#' => {
                self.pos += 1;
                let allow_colon = first == '.';
                let value =
                    self.take_while(|c| is_word(c) || c == '-' || (allow_colon && c == ':'));
                if value.is_empty() {
                    return Err(self.fail(start, unexpected));
                }
                Ok(if first == '.' {
                    Attr::Class(value)
                } else {
                    Attr::Id(value)
                })
            }
            c if c == '@' || c == ':' || c == '_' || c.is_ascii_alphabetic() => {
                self.pos += 1;
                self.take_while(|c| is_word(c) || c == '-');
                let key = &self.src[start..self.pos];
                // A flag keeps the space after it: the next attribute needs it.
                let after_key = self.pos;
                self.skip_whitespace();
                if !self.eat("=") {
                    self.pos = after_key;
                    return Ok(Attr::Flag(key));
                }
                self.skip_whitespace();
                let value = self.value(key)?;
                Ok(Attr::Pair { key, value })
            }
            _ => Err(self.fail(start, unexpected)),
        }
    }

    /// A quoted value, or a bare one that stops at whitespace or the tag's end.
    fn value(&mut self, key: &str) -> Result<&'a str, Error> {
        let start = self.pos;
        if let Some(quote @ ('"' | '\'')) = self.peek() {
            let Some(len) = self.rest()[1..].find(quote) else {
                let key = key.to_string();
                return Err(self.fail(start, ErrorKind::UnterminatedValue { key }));
            };
            self.pos += len + 2;
            return Ok(&self.src[start + 1..self.pos - 1]);
        }
        while let Some(c) = self.peek().filter(|c| is_bare(*c)) {
            let rest = self.rest();
            if rest.starts_with("~}") || rest.starts_with("/~}") {
                break;
            }
            self.pos += c.len_utf8();
        }
        if self.pos == start {
            let key = key.to_string();
            return Err(self.fail(start, ErrorKind::MissingValue { key }));
        }
        Ok(&self.src[start..self.pos])
    }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_bare(c: char) -> bool {
    !c.is_whitespace() && !matches!(c, '"' | '\'' | '=' | '<' | '>' | '`')
}
