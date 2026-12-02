// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the engine accepts: SPEC.md, case by case.

use spellbook_engine::{parse, Attr, Block, Node};

fn nodes(src: &str) -> Vec<Node<'_>> {
    parse(src).unwrap().nodes
}

fn block<'a>(node: &'a Node<'a>) -> &'a Block<'a> {
    match node {
        Node::Block(block) => block,
        Node::Markdown(text) => panic!("expected a block, found markdown {text:?}"),
    }
}

fn only_block(src: &str) -> Block<'_> {
    let mut nodes = nodes(src);
    assert_eq!(nodes.len(), 1, "{nodes:?}");
    match nodes.remove(0) {
        Node::Block(block) => block,
        Node::Markdown(text) => panic!("expected a block, found markdown {text:?}"),
    }
}

#[test]
fn markdown_alone_comes_back_untouched() {
    let src = "# Title\n\nA { brace, a ~ tilde and a } brace.\n";
    assert_eq!(nodes(src), [Node::Markdown(src)]);
    assert_eq!(nodes(""), []);
}

#[test]
fn a_block_carries_its_name_attributes_body_and_line() {
    let all = nodes("intro\n\n{~ alert type=\"info\" ~}\n**Body.**\n{~~}\nafter");
    assert_eq!(all[0], Node::Markdown("intro\n\n"));
    let alert = block(&all[1]);
    assert_eq!(alert.name, "alert");
    assert_eq!(
        alert.attrs,
        [Attr::Pair {
            key: "type",
            value: "info"
        }]
    );
    assert_eq!(alert.line, 3);
    let body = alert.body.as_ref().unwrap();
    assert_eq!(body.source, "\n**Body.**\n");
    assert_eq!(body.nodes, [Node::Markdown("\n**Body.**\n")]);
    assert_eq!(all[2], Node::Markdown("\nafter"));
}

#[test]
fn a_top_level_self_closing_block_swallows_nothing() {
    let all = nodes("before\n\n{~ hr /~}\n\nMIDDLE\n\n{~ alert ~}\nBODY\n{~~}\n\nafter\n");
    assert_eq!(all.len(), 5);
    assert_eq!(block(&all[1]).name, "hr");
    assert_eq!(block(&all[1]).body, None);
    assert_eq!(all[2], Node::Markdown("\n\nMIDDLE\n\n"));
    assert_eq!(block(&all[3]).body.as_ref().unwrap().source, "\nBODY\n");
    assert_eq!(all[4], Node::Markdown("\n\nafter\n"));
}

#[test]
fn self_closing_blocks_sit_inside_a_block() {
    let cards = only_block("{~ cards ~}\n{~ tile name=\"A\" /~}\ntext\n{~ tile name=\"B\" /~}{~~}");
    let body = cards.body.unwrap();
    assert_eq!(
        body.source,
        "\n{~ tile name=\"A\" /~}\ntext\n{~ tile name=\"B\" /~}"
    );
    assert_eq!(body.nodes.len(), 4);
    assert_eq!(body.nodes[0], Node::Markdown("\n"));
    assert_eq!(block(&body.nodes[1]).get("name"), Some("A"));
    assert_eq!(block(&body.nodes[1]).line, 2);
    assert_eq!(body.nodes[2], Node::Markdown("\ntext\n"));
    assert_eq!(block(&body.nodes[3]).get("name"), Some("B"));
    assert_eq!(block(&body.nodes[3]).body, None);
}

#[test]
fn an_empty_body_is_a_body_not_a_self_closing_block() {
    let body = only_block("{~ card ~}{~~}").body.unwrap();
    assert_eq!(body.source, "");
    assert_eq!(body.nodes, []);
}

#[test]
fn every_attribute_form_is_read_in_order() {
    let tag = "{~ nav .main-nav .md:flex #top hx-get=\"/api\" @click='go()' :open=yes value=0.5 striped ~}{~~}";
    assert_eq!(
        only_block(tag).attrs,
        [
            Attr::Class("main-nav"),
            Attr::Class("md:flex"),
            Attr::Id("top"),
            Attr::Pair {
                key: "hx-get",
                value: "/api"
            },
            Attr::Pair {
                key: "@click",
                value: "go()"
            },
            Attr::Pair {
                key: ":open",
                value: "yes"
            },
            Attr::Pair {
                key: "value",
                value: "0.5"
            },
            Attr::Flag("striped"),
        ]
    );
}

#[test]
fn a_quoted_value_may_hold_the_other_quote_a_tag_end_and_a_newline() {
    let block =
        only_block("{~ card title='a \"quoted\" bit' note=\"ends ~} and /~} here\nok\" /~}");
    assert_eq!(block.get("title"), Some("a \"quoted\" bit"));
    assert_eq!(block.get("note"), Some("ends ~} and /~} here\nok"));
    assert_eq!(only_block("{~ a k=\"\" /~}").get("k"), Some(""));
}

#[test]
fn a_bare_value_stops_at_the_end_of_the_tag() {
    assert_eq!(only_block("{~ a k=v~}{~~}").get("k"), Some("v"));
    let slash = only_block("{~ a href=/x/~}");
    assert_eq!(slash.get("href"), Some("/x"));
    assert_eq!(slash.body, None);
    assert_eq!(
        only_block("{~ a href=/x/y ~}{~~}").get("href"),
        Some("/x/y")
    );
}

#[test]
fn whitespace_and_newlines_may_sit_between_the_parts_of_a_tag() {
    let block = only_block("{~card\n  title = \"T\"\n  wide\n/~}");
    assert_eq!(block.name, "card");
    assert_eq!(block.get("title"), Some("T"));
    assert!(block.has_flag("wide"));
    assert!(!block.has_flag("title"));
    assert_eq!(only_block("{~hr/~}").name, "hr");
}

#[test]
fn a_flag_may_come_before_any_other_attribute() {
    let block = only_block("{~ tile lead name=\"A\" .wide #top end /~}");
    assert_eq!(
        block.attrs,
        [
            Attr::Flag("lead"),
            Attr::Pair {
                key: "name",
                value: "A"
            },
            Attr::Class("wide"),
            Attr::Id("top"),
            Attr::Flag("end"),
        ]
    );
    assert!(only_block("{~ accordion open title=\"x\" ~}{~~}").has_flag("open"));
}

#[test]
fn get_returns_the_last_pair_and_ignores_flags() {
    let block = only_block("{~ a k=1 k=2 flag /~}");
    assert_eq!(block.get("k"), Some("2"));
    assert_eq!(block.get("flag"), None);
    assert_eq!(block.get("missing"), None);
}

#[test]
fn classes_put_shorthand_first_and_keep_each_once() {
    let block = only_block("{~ a class=\"c3 c1\" .c1 .c2 class='c4' /~}");
    assert_eq!(block.classes(), ["c1", "c2", "c3", "c4"]);
    assert!(only_block("{~ a /~}").classes().is_empty());
}

#[test]
fn an_explicit_id_wins_over_the_first_shorthand() {
    assert_eq!(only_block("{~ a #one #two /~}").id(), Some("one"));
    assert_eq!(only_block("{~ a #one id=\"real\" /~}").id(), Some("real"));
    assert_eq!(only_block("{~ a /~}").id(), None);
}

#[test]
fn tags_in_a_code_fence_are_text() {
    for src in [
        "```\n{~ alert ~}\n```\n",
        "~~~\n{~~}\n~~~\n",
        "```markdown\n{~ a ~}\n```\n",
        "  ```\n{~ a ~}\n  ```\n",
        "\t~~~\n{~ a ~}\n\t~~~\n",
    ] {
        assert_eq!(nodes(src), [Node::Markdown(src)], "{src:?}");
    }
}

#[test]
fn a_fence_closes_only_on_its_own_mark_at_least_as_long_and_alone() {
    // None of these closes the fence, so the tag after each stays text.
    for inner in ["~~~", "```", "```` x", "````python"] {
        let src = format!("````\n{inner}\n{{~ a ~}}\n````\n");
        assert_eq!(nodes(&src), [Node::Markdown(src.as_str())], "{inner:?}");
    }
    // The other mark never closes it, whatever its length.
    for src in ["```\n~~~\n{~ a ~}\n```\n", "~~~\n````\n{~ a ~}\n~~~\n"] {
        assert_eq!(nodes(src), [Node::Markdown(src)], "{src:?}");
    }
    // A longer closer does close it, and the tag after is a tag.
    let all = nodes("```\ncode\n`````  \n{~ hr /~}");
    assert_eq!(block(&all[1]).name, "hr");
}

#[test]
fn a_fence_left_open_runs_to_the_end() {
    let src = "```\n{~ never ~}\n";
    assert_eq!(nodes(src), [Node::Markdown(src)]);
}

#[test]
fn a_fence_marker_counts_only_at_the_start_of_a_line() {
    let all = nodes("text ```\n{~ hr /~}");
    assert_eq!(block(&all[1]).name, "hr");
    let all = nodes("{~ hr /~} ```\n{~ hr /~}");
    assert_eq!(all.len(), 3);
    let all = nodes("``\n{~ hr /~}");
    assert_eq!(block(&all[1]).name, "hr");
}

#[test]
fn a_backtick_line_with_a_backtick_in_its_info_is_not_a_fence() {
    let all = nodes("```a`b\n{~ hr /~}");
    assert_eq!(block(&all[1]).name, "hr");
    // A tilde fence has no such limit.
    let src = "~~~a`b\n{~ hr /~}\n";
    assert_eq!(nodes(src), [Node::Markdown(src)]);
}

#[test]
fn a_fence_inside_a_body_hides_tags_and_the_close() {
    let card = only_block("{~ card ~}\n```\n{~ alert ~}\n{~~}\n```\n{~~}");
    let body = card.body.unwrap();
    assert_eq!(body.source, "\n```\n{~ alert ~}\n{~~}\n```\n");
    assert_eq!(body.nodes, [Node::Markdown(body.source)]);
}

#[test]
fn text_beyond_ascii_passes_through_whole() {
    let all = nodes("déjà vu ✅\n{~ card title=\"naïve — ✅\" ~}\nçа\n{~~}\n終");
    assert_eq!(all[0], Node::Markdown("déjà vu ✅\n"));
    assert_eq!(block(&all[1]).get("title"), Some("naïve — ✅"));
    assert_eq!(block(&all[1]).body.as_ref().unwrap().source, "\nçа\n");
    assert_eq!(all[2], Node::Markdown("\n終"));
}
