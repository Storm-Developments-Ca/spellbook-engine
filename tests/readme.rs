// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The README's badges state numbers. This keeps them true.

use std::fs;
use std::path::Path;

/// Every `.rs` file under `dir`, read whole.
fn rust_files(dir: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut files: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.retain(|path| path.extension().is_some_and(|ext| ext == "rs"));
    files
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
}

#[test]
fn the_badges_match_the_repository() {
    let readme = include_str!("../README.md");
    let sources = rust_files("src");
    // Split so this file's own needle is not counted as a test.
    let marker = concat!("#[", "test]");
    let unit_tests: usize = sources
        .iter()
        .chain(&rust_files("tests"))
        .map(|file| file.matches(marker).count())
        .sum();
    let tests = unit_tests + readme.matches("```rust").count();
    let dependencies = include_str!("../Cargo.lock").matches("[[package]]").count() - 1;

    for badge in [
        format!("badge/tests-{tests}-"),
        format!("badge/source_files-{}-", sources.len()),
        format!("badge/dependencies-{dependencies}-"),
    ] {
        assert!(
            readme.contains(&badge),
            "the README has no `{badge}` badge: update its number"
        );
    }
}
