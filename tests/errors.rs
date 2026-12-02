// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the engine refuses, and where it points.

use spellbook_engine::{parse, ErrorKind};

/// The error's kind, line and column.
fn refusal(src: &str) -> (ErrorKind, usize, usize) {
    let err = parse(src).unwrap_err();
    (err.kind, err.line, err.column)
}

fn nested(outer: &str, inner: &str) -> ErrorKind {
    ErrorKind::NestedBlock {
        outer: outer.to_string(),
        inner: inner.to_string(),
    }
}

#[test]
fn a_block_with_a_body_inside_a_block_is_refused() {
    let src = "{~ card ~}\nouter\n  {~ alert type=\"info\" ~}\nINNER\n{~~}\n{~~}";
    assert_eq!(refusal(src), (nested("card", "alert"), 3, 3));
    // A self-closing block before it does not lift the rule.
    assert_eq!(
        refusal("{~ a ~}{~ b /~}{~ c ~}{~~}{~~}"),
        (nested("a", "c"), 1, 16)
    );
}

#[test]
fn a_close_with_nothing_open_is_refused() {
    assert_eq!(refusal("text\n\n{~~}"), (ErrorKind::StrayClose, 3, 1));
    assert_eq!(refusal("{~ a ~}{~~} {~~}"), (ErrorKind::StrayClose, 1, 13));
    assert_eq!(refusal("{~ a /~}{~~}"), (ErrorKind::StrayClose, 1, 9));
}

#[test]
fn a_block_never_closed_is_reported_at_its_opening_tag() {
    let unclosed = ErrorKind::UnclosedBlock {
        name: "card".to_string(),
    };
    assert_eq!(
        refusal("intro\n {~ card ~}\nno close"),
        (unclosed.clone(), 2, 2)
    );
    // A self-closing block or an open fence does not close it.
    assert_eq!(refusal("{~ card ~}{~ hr /~}"), (unclosed.clone(), 1, 1));
    assert_eq!(refusal("{~ card ~}\n```\n{~~}\n"), (unclosed, 1, 1));
}

#[test]
fn a_tag_never_closed_is_refused() {
    assert_eq!(
        refusal("a\n{~ card title=\"x\""),
        (ErrorKind::UnclosedTag, 2, 1)
    );
    assert_eq!(refusal("{~ card"), (ErrorKind::UnclosedTag, 1, 1));
    assert_eq!(refusal("{~ card flag"), (ErrorKind::UnclosedTag, 1, 1));
    assert_eq!(
        refusal("{~ card } ~"),
        (ErrorKind::UnexpectedCharacter { found: '}' }, 1, 9)
    );
}

#[test]
fn a_tag_with_no_name_is_refused() {
    for src in ["{~ ~}", "{~", "{~~ }", "{~ .hero ~}", "{~ =x ~}", "{~ é ~}"] {
        assert_eq!(refusal(src), (ErrorKind::MissingName, 1, 1), "{src:?}");
    }
}

#[test]
fn a_character_that_fits_no_attribute_is_refused_where_it_stands() {
    let unexpected = |found| ErrorKind::UnexpectedCharacter { found };
    assert_eq!(refusal("{~ a ! ~}"), (unexpected('!'), 1, 6));
    assert_eq!(refusal("{~ card-x ~}"), (unexpected('-'), 1, 8));
    assert_eq!(refusal("{~ a k=\"v\"x\" ~}"), (unexpected('x'), 1, 11));
    assert_eq!(refusal("{~ a . ~}"), (unexpected('.'), 1, 6));
    assert_eq!(refusal("{~ a # ~}"), (unexpected('#'), 1, 6));
    assert_eq!(refusal("{~ a #a:b ~}"), (unexpected(':'), 1, 8));
    assert_eq!(refusal("é\n{~ a é ~}"), (unexpected('é'), 2, 6));
    assert_eq!(refusal("{~ a 9k=1 ~}"), (unexpected('9'), 1, 6));
    assert_eq!(refusal("{~ a .b.c ~}"), (unexpected('.'), 1, 8));
    assert_eq!(refusal("{~ card.hero ~}"), (unexpected('.'), 1, 8));
}

#[test]
fn a_key_with_no_value_after_its_equals_is_refused() {
    let missing = ErrorKind::MissingValue {
        key: "k".to_string(),
    };
    assert_eq!(refusal("{~ a k= ~}"), (missing.clone(), 1, 9));
    assert_eq!(refusal("{~ a k=/~}"), (missing.clone(), 1, 8));
    assert_eq!(refusal("{~ a k=<b> ~}"), (missing.clone(), 1, 8));
    assert_eq!(refusal("{~ a k="), (missing, 1, 8));
}

#[test]
fn a_quoted_value_with_no_closing_quote_is_refused_at_its_quote() {
    let open = ErrorKind::UnterminatedValue {
        key: "title".to_string(),
    };
    assert_eq!(refusal("{~ a title=\"x ~}\n{~~}"), (open.clone(), 1, 12));
    assert_eq!(refusal("{~ a title='x\" ~}"), (open, 1, 12));
}

#[test]
fn columns_count_characters_not_bytes() {
    assert_eq!(refusal("ééé {~~}"), (ErrorKind::StrayClose, 1, 5));
}

#[test]
fn every_error_says_where_and_why() {
    let message = |src| parse(src).unwrap_err().to_string();
    assert_eq!(
        message("{~ a"),
        "line 1, column 1: `{~` is never closed with `~}`"
    );
    assert_eq!(
        message("{~~}"),
        "line 1, column 1: `{~~}` closes nothing: no block is open"
    );
    assert_eq!(
        message("{~ a ~}"),
        "line 1, column 1: block `a` is never closed with `{~~}`"
    );
    assert_eq!(
        message("{~ a ~}{~ b ~}"),
        "line 1, column 8: block `b` opens inside `a`: only a self-closing block may sit inside a block"
    );
    assert_eq!(message("{~ ~}"), "line 1, column 1: tag has no block name");
    assert_eq!(
        message("{~ a ! ~}"),
        "line 1, column 6: unexpected `!` in a tag"
    );
    assert_eq!(
        message("{~ a k= ~}"),
        "line 1, column 9: attribute `k` has no value"
    );
    assert_eq!(
        message("{~ a k=\"v ~}"),
        "line 1, column 8: value of `k` has no closing quote"
    );
    let err: Box<dyn std::error::Error> = Box::new(parse("{~~}").unwrap_err());
    assert!(err.source().is_none());
}
