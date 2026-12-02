# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the crate follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-02

### Changed

- The licence is now MPL-2.0. It was AGPL-3.0. Versions 0.1.0 and 0.1.1 stay
  under the AGPL-3.0 they were published with.

Nothing about how the engine reads a document has changed.

## [0.1.1] - 2026-11-29

### Fixed

- A flag written before another attribute is read: `{~ tile lead name="A" /~}`
  was refused, though SPEC.md says attributes come in any order.

## [0.1.0] - 2026-11-28

### Added

- `parse`: splits a document into markdown and block segments.
- The syntax in [SPEC.md](SPEC.md): tags, attributes, code fences, the nesting
  rule and the errors.
- Python glue in `python/`: the module `spellbook_engine`, built with PyO3.
