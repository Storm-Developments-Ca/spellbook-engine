# SpellBlock syntax

What `spellbook-engine` accepts, and what it refuses. Version 0.1.

## Tags

A tag starts at `{~` and is one of three forms.

| Form | Meaning |
|------|---------|
| `{~ name attrs ~}` | Opens a block. Its body runs to the next `{~~}`. |
| `{~ name attrs /~}` | A self-closing block. It has no body. |
| `{~~}` | Closes the open block. Written exactly so, with no space. |

Whitespace, newlines included, may sit anywhere between the parts of a tag.

A **name** is one or more ASCII letters, digits or underscores.

## Attributes

Attributes follow the name, separated by whitespace, in any order.

| Form | Example | Notes |
|------|---------|-------|
| Quoted pair | `title="A 'quoted' bit"` | Either quote. No escapes: the value ends at the next matching quote, and may hold `~}`. |
| Bare pair | `value=0.5` | Ends at whitespace or the end of the tag. Cannot hold `"`, `'`, `=`, `<`, `>` or a backtick. |
| Flag | `striped` | A key with no value. |
| Class | `.hero`, `.md:flex` | ASCII letters, digits, `_`, `-`, `:`. |
| Id | `#main` | ASCII letters, digits, `_`, `-`. |

A **key** starts with an ASCII letter, `_`, `@` or `:`, and continues with ASCII
letters, digits, `_` or `-`. Whitespace may surround the `=`.

A bare value stops before `/~}`, so `{~ a href=/x/~}` gives `/x`. Quote a value
that ends in a slash.

The engine keeps attributes in the order written. `Block` offers the merged
readings every host should share:

- `get(key)`: the last pair named `key`.
- `classes()`: `.name` shorthands first, then each word of every `class="..."`, each class once.
- `id()`: `id="..."` if written, else the first `#name`.

## Code fences

A tag inside a fenced code block is text, not a tag.

- A fence opens on a line whose first non-blank characters are three or more
  backticks, or three or more tildes. A backtick fence whose info string holds
  a backtick is not a fence.
- It closes on a line with the same character, at least as many of them, and
  nothing else.
- A fence left open runs to the end of the document.

Inline code is not exempt: `` `{~` `` in a sentence is still a tag. Put literal
syntax in a fence.

## Nesting

A block's body holds markdown and self-closing blocks. A tag that opens a body
inside a body is an error.

## Errors

Every error carries the line and column where its tag starts.

| Error | Cause |
|-------|-------|
| `UnclosedTag` | `{~` with no `~}` after it. |
| `MissingName` | A tag with no name, such as `{~ ~}`. |
| `StrayClose` | `{~~}` with no block open. |
| `UnclosedBlock` | A block never closed. Reported at its opening tag. |
| `NestedBlock` | A block with a body inside another block. |
| `UnexpectedCharacter` | A character that fits no attribute form. |
| `MissingValue` | `key=` with nothing after it. |
| `UnterminatedValue` | A quoted value with no closing quote. |

## Output

`parse` returns the document's nodes in source order: `Markdown` slices, exactly
as written, and `Block`s. An empty slice is dropped. A block's `body.source` is
its body exactly as written; `body.nodes` is the same body split.
