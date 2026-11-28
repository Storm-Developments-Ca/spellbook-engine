# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the crate follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `parse`: splits a document into markdown and block segments.
- The syntax in [SPEC.md](SPEC.md): tags, attributes, code fences, the nesting
  rule and the errors.
- Python glue in `python/`: the module `spellbook_engine`, built with PyO3.
