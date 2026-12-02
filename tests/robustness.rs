// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whatever the input, the engine answers and loses nothing.

use spellbook_engine::{parse, Node};

/// Pieces a hostile or sloppy document is made of, multi-byte text included.
const PIECES: &[&str] = &[
    "{~", "~}", "/~}", "{~~}", "{", "~", "}", "/", " ", "\n", "\t", "```", "~~~", "````", "`",
    "name", "card", "k", "=", "\"", "'", ".", "#", "@", ":", "-", "_", "0", "<", "é", "✅", "終",
    "text ", "{~ a ~}", "{~ a /~}", "k=\"v\"", "k=v",
];

/// A small deterministic generator: the same documents on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % 1_000_003).unwrap()
    }
}

fn soup(rng: &mut Rng) -> String {
    let len = rng.next() % 24;
    (0..len)
        .map(|_| PIECES[rng.next() % PIECES.len()])
        .collect()
}

/// The markdown of `nodes`, which must appear in `src` in order.
fn markdown_in_order(src: &str, nodes: &[Node<'_>]) {
    let mut from = 0;
    for node in nodes {
        match node {
            Node::Markdown(text) => {
                assert!(!text.is_empty(), "empty markdown node in {src:?}");
                let found = src[from..]
                    .find(text)
                    .unwrap_or_else(|| panic!("{text:?} lost in {src:?}"));
                from += found + text.len();
            }
            Node::Block(block) => {
                if let Some(body) = &block.body {
                    assert!(src.contains(body.source));
                    markdown_in_order(body.source, &body.nodes);
                    for child in &body.nodes {
                        if let Node::Block(child) = child {
                            assert_eq!(child.body, None, "a body inside a body in {src:?}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn any_soup_of_syntax_parses_or_is_refused_without_a_panic() {
    let mut rng = Rng(0x5EED_CAFE);
    let (mut accepted, mut refused) = (0, 0);
    for _ in 0..20_000 {
        let src = soup(&mut rng);
        match parse(&src) {
            Ok(doc) => {
                accepted += 1;
                markdown_in_order(&src, &doc.nodes);
            }
            Err(err) => {
                refused += 1;
                assert!(err.line >= 1 && err.line <= src.matches('\n').count() + 1);
                assert!(err.column >= 1 && err.column <= src.chars().count() + 1);
                assert!(!err.to_string().is_empty());
            }
        }
    }
    // The soup must exercise both outcomes, or it proves nothing.
    assert!(
        accepted > 1_000 && refused > 1_000,
        "{accepted} accepted, {refused} refused"
    );
}

#[test]
fn a_document_with_no_tag_is_one_markdown_node() {
    let mut rng = Rng(0xD0C5);
    for _ in 0..2_000 {
        let src = soup(&mut rng).replace("{~", "{ ~");
        if src.is_empty() {
            continue;
        }
        assert_eq!(parse(&src).unwrap().nodes, [Node::Markdown(src.as_str())]);
    }
}
