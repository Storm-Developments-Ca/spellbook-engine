# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the crate follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
