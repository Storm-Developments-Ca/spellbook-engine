# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""The glue hands the engine's answers to Python unchanged."""

import importlib.metadata
import pathlib
import re

import pytest
import spellbook_engine
from spellbook_engine import Block, Body, SpellbookSyntaxError, parse


def test_markdown_is_str_and_a_block_is_a_block():
    intro, alert, rest = parse('Intro.\n\n{~ alert type="info" ~}\n**Body.**\n{~~}\nafter')
    assert intro == "Intro.\n\n"
    assert rest == "\nafter"
    assert isinstance(alert, Block)
    assert (alert.name, alert.line) == ("alert", 3)
    assert isinstance(alert.body, Body)
    assert alert.body.source == "\n**Body.**\n"
    assert alert.body.nodes == ["\n**Body.**\n"]
    assert parse("") == []


def test_self_closing_blocks_arrive_parsed_inside_a_body():
    (cards,) = parse('{~ cards ~}\n{~ tile name="A" /~}\ntext\n{~ tile name="B" /~}{~~}')
    newline, first, text, second = cards.body.nodes
    assert (newline, text) == ("\n", "\ntext\n")
    assert (first.name, first.get("name"), first.body, first.line) == ("tile", "A", None, 2)
    assert second.get("name") == "B"


def test_attributes_keep_their_order_and_kind():
    (nav,) = parse("{~ nav .main #top hx-get=\"/api\" value=0.5 striped /~}")
    assert nav.attrs == [
        ("class", "main", None),
        ("id", "top", None),
        ("pair", "hx-get", "/api"),
        ("pair", "value", "0.5"),
        ("flag", "striped", None),
    ]
    assert nav.has_flag("striped")
    assert not nav.has_flag("value")
    assert not nav.has_flag("main")


def test_the_shared_readings_are_the_engines():
    (block,) = parse("{~ a k=1 k=2 class=\"c3 c1\" .c1 .c2 #one id=\"real\" /~}")
    assert block.get("k") == "2"
    assert block.get("missing") is None
    assert block.get("missing", "fallback") == "fallback"
    assert block.get("k", "fallback") == "2"
    assert block.classes() == ["c1", "c2", "c3"]
    assert block.id() == "real"
    (bare,) = parse("{~ a #one #two /~}")
    assert (bare.id(), bare.classes()) == ("one", [])


def test_text_beyond_ascii_survives_the_crossing():
    before, card, after = parse('déjà ✅\n{~ card title="naïve — ✅" ~}\nçа\n{~~}\n終')
    assert (before, after) == ("déjà ✅\n", "\n終")
    assert card.get("title") == "naïve — ✅"
    assert card.body.source == "\nçа\n"


@pytest.mark.parametrize(
    ("source", "kind", "line", "column"),
    [
        ("{~ a ~}\n  {~ b ~}\n{~~}\n{~~}", "NestedBlock", 2, 3),
        ("text\n\n{~~}", "StrayClose", 3, 1),
        ("{~ card ~}\nno close", "UnclosedBlock", 1, 1),
        ("{~ card", "UnclosedTag", 1, 1),
        ("{~ ~}", "MissingName", 1, 1),
        ("{~ a ! ~}", "UnexpectedCharacter", 1, 6),
        ("{~ a k= ~}", "MissingValue", 1, 9),
        ('{~ a k="v ~}', "UnterminatedValue", 1, 8),
    ],
)
def test_a_refused_document_raises_with_kind_line_and_column(source, kind, line, column):
    with pytest.raises(SpellbookSyntaxError) as raised:
        parse(source)
    error = raised.value
    assert (error.kind, error.line, error.column) == (kind, line, column)
    assert isinstance(error, ValueError)
    assert str(error).startswith(f"line {line}, column {column}: ")


def test_the_error_message_is_the_engines():
    with pytest.raises(SpellbookSyntaxError) as raised:
        parse("{~ a ~}{~ b ~}")
    assert str(raised.value) == (
        "line 1, column 8: block `b` opens inside `a`: "
        "only a self-closing block may sit inside a block"
    )


def test_blocks_cannot_be_changed_or_built_by_hand():
    (block,) = parse("{~ a /~}")
    with pytest.raises(AttributeError):
        block.name = "b"
    with pytest.raises(TypeError):
        Block()
    assert repr(block) == 'Block(name="a", line=1)'


def test_parse_takes_only_str():
    with pytest.raises(TypeError):
        parse(b"{~ a /~}")


def test_the_readme_example_runs():
    readme = pathlib.Path(__file__).parent.parent / "README.md"
    (example,) = re.findall(r"```python\n(.*?)```", readme.read_text(), re.DOTALL)
    exec(example, {})


def test_the_module_ships_its_type_hints():
    package = pathlib.Path(spellbook_engine.__file__).parent
    assert (package / "py.typed").exists()
    assert (package / "__init__.pyi").exists()


def test_the_install_carries_the_license():
    files = importlib.metadata.files("spellbook-engine") or []
    assert any(file.name == "LICENSE" for file in files)


def test_the_install_describes_the_python_module():
    description = importlib.metadata.metadata("spellbook-engine").get_payload()
    assert description.startswith("# spellbook-engine for Python")

