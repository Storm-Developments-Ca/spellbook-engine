// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![doc = include_str!("../README.md")]

mod error;
mod scan;
mod tag;

pub use error::{Error, ErrorKind};

use scan::Scanner;
use tag::{read_tag, Head, Tag};

/// A parsed document: markdown and blocks, in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<'a> {
    /// The top-level nodes.
    pub nodes: Vec<Node<'a>>,
}

/// One piece of a document or of a block's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node<'a> {
    /// Markdown, untouched. The host renders it.
    Markdown(&'a str),
    /// A block. Inside a body it is always self-closing.
    Block(Block<'a>),
}

/// One block: `{~ name ... ~}body{~~}` or `{~ name ... /~}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block<'a> {
    /// The block name.
    pub name: &'a str,
    /// The attributes, in the order written.
    pub attrs: Vec<Attr<'a>>,
    /// The body. `None` for a self-closing block.
    pub body: Option<Body<'a>>,
    /// 1-based line of the opening tag.
    pub line: usize,
}

/// What sits between a block's opening tag and its `{~~}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body<'a> {
    /// The body exactly as written, self-closing tags included.
    pub source: &'a str,
    /// The body split into markdown and self-closing blocks.
    pub nodes: Vec<Node<'a>>,
}

/// One attribute of a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attr<'a> {
    /// `key="value"`, `key='value'` or `key=value`.
    Pair {
        /// The attribute name.
        key: &'a str,
        /// The value, quotes removed.
        value: &'a str,
    },
    /// A bare `key`.
    Flag(&'a str),
    /// `.name`
    Class(&'a str),
    /// `#name`
    Id(&'a str),
}

impl<'a> Block<'a> {
    /// The value of `key`. The last one written wins.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&'a str> {
        self.attrs.iter().rev().find_map(|attr| match attr {
            Attr::Pair { key: k, value } if *k == key => Some(*value),
            _ => None,
        })
    }

    /// Whether the bare flag `key` is present.
    #[must_use]
    pub fn has_flag(&self, key: &str) -> bool {
        self.attrs.contains(&Attr::Flag(key))
    }

    /// Every class once: `.name` shorthands first, then each `class="..."` word.
    #[must_use]
    pub fn classes(&self) -> Vec<&'a str> {
        let shorthand = self.attrs.iter().filter_map(|attr| match attr {
            Attr::Class(name) => Some(*name),
            _ => None,
        });
        let explicit = self
            .attrs
            .iter()
            .filter_map(|attr| match attr {
                Attr::Pair {
                    key: "class",
                    value,
                } => Some(value.split_whitespace()),
                _ => None,
            })
            .flatten();
        let mut classes = Vec::new();
        for class in shorthand.chain(explicit) {
            if !classes.contains(&class) {
                classes.push(class);
            }
        }
        classes
    }

    /// The id: `id="..."` if written, else the first `#name`.
    #[must_use]
    pub fn id(&self) -> Option<&'a str> {
        self.get("id").or_else(|| {
            self.attrs.iter().find_map(|attr| match attr {
                Attr::Id(name) => Some(*name),
                _ => None,
            })
        })
    }
}

/// Split a document into markdown and blocks.
///
/// # Errors
///
/// Refuses a document with a malformed tag, a block left open, a `{~~}` that
/// closes nothing, or a block with a body inside another block.
pub fn parse(src: &str) -> Result<Document<'_>, Error> {
    let mut scanner = Scanner::new(src);
    let mut nodes = Vec::new();
    let mut text_start = 0;
    while let Some(at) = scanner.next_tag() {
        let (tag, end) = read_tag(src, at)?;
        scanner.pos = end;
        push_markdown(&mut nodes, &src[text_start..at]);
        let block = match tag {
            Tag::Close => return Err(Error::at(src, at, ErrorKind::StrayClose)),
            Tag::SelfClosing(head) => block(src, at, head, None),
            Tag::Open(head) => {
                let body = read_body(src, &mut scanner, at, head.name)?;
                block(src, at, head, Some(body))
            }
        };
        nodes.push(Node::Block(block));
        text_start = scanner.pos;
    }
    push_markdown(&mut nodes, &src[text_start..]);
    Ok(Document { nodes })
}

/// Read up to the `{~~}` that closes the block opened at `open_at`.
fn read_body<'a>(
    src: &'a str,
    scanner: &mut Scanner<'a>,
    open_at: usize,
    outer: &str,
) -> Result<Body<'a>, Error> {
    let start = scanner.pos;
    let mut nodes = Vec::new();
    let mut text_start = start;
    while let Some(at) = scanner.next_tag() {
        let (tag, end) = read_tag(src, at)?;
        scanner.pos = end;
        push_markdown(&mut nodes, &src[text_start..at]);
        match tag {
            Tag::Close => {
                let source = &src[start..at];
                return Ok(Body { source, nodes });
            }
            Tag::SelfClosing(head) => nodes.push(Node::Block(block(src, at, head, None))),
            Tag::Open(head) => {
                let kind = ErrorKind::NestedBlock {
                    outer: outer.to_string(),
                    inner: head.name.to_string(),
                };
                return Err(Error::at(src, at, kind));
            }
        }
        text_start = end;
    }
    let name = outer.to_string();
    Err(Error::at(src, open_at, ErrorKind::UnclosedBlock { name }))
}

fn block<'a>(src: &'a str, at: usize, head: Head<'a>, body: Option<Body<'a>>) -> Block<'a> {
    Block {
        name: head.name,
        attrs: head.attrs,
        body,
        line: src[..at].matches('\n').count() + 1,
    }
}

fn push_markdown<'a>(nodes: &mut Vec<Node<'a>>, text: &'a str) {
    if !text.is_empty() {
        nodes.push(Node::Markdown(text));
    }
}
