//! Tests the part of `build.rs` that decides what release builds contain.

#![allow(clippy::expect_used, clippy::indexing_slicing)]

#[path = "../build/embed.rs"]
mod embed;

use std::fs;
use std::path::PathBuf;

use embed::embed;

/// A directory like the one that cargo-leptos writes. Each test needs a name of its own.
fn built_assets(test: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory");
    for file in ["ferrix.css", "ferrix.js", "ferrix.wasm", "ferrix.d.ts"] {
        for suffix in ["", ".gz", ".br"] {
            fs::write(directory.join(format!("{file}{suffix}")), file).expect("a file");
        }
    }
    directory
}

/// The base name of all assets, which contains the hash.
fn output_name(code: &str) -> &str {
    code.split('"').nth(1).expect("a name")
}

#[test]
fn the_name_changes_with_the_content_of_every_file() {
    let directory = built_assets("hash");
    let mut names = vec![output_name(&embed(&directory).expect("code")).to_owned()];
    assert_eq!(
        output_name(&embed(&directory).expect("code")),
        names[0],
        "the same content should keep its name"
    );

    for file in ["ferrix.css", "ferrix.js", "ferrix.wasm"] {
        fs::write(directory.join(file), "changed").expect("a file");
        let name = output_name(&embed(&directory).expect("code")).to_owned();
        assert!(!names.contains(&name), "{file} does not change the name");
        names.push(name);
    }
}

#[test]
fn a_build_without_compression_is_rejected() {
    let directory = built_assets("uncompressed");
    fs::remove_file(directory.join("ferrix.js.br")).expect("a file");

    let error = embed(&directory).expect_err("an error").to_string();

    assert_eq!(error, "ferrix.js.br is missing");
}

#[test]
fn a_file_that_would_be_missing_in_the_binary_is_rejected() {
    let directory = built_assets("unexpected");
    fs::create_dir(directory.join("snippets")).expect("a directory");

    let error = embed(&directory).expect_err("an error").to_string();

    assert_eq!(error, "snippets is not expected");
}
