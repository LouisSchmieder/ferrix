//! Tests the part of `build.rs` that reads the translation files.

#![allow(clippy::expect_used, clippy::indexing_slicing)]

#[path = "../build/translations.rs"]
mod translations;

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

/// A directory with translation files, and one for the output of `generate`. Each test needs a
/// name of its own.
fn directories(test: &str, files: &[(&str, &str)]) -> (PathBuf, PathBuf) {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&directory);
    let (locales, out) = (directory.join("locales"), directory.join("out"));
    fs::create_dir_all(&locales).expect("a directory");
    for (name, content) in files {
        fs::write(locales.join(name), content).expect("a file");
    }
    (locales, out)
}

fn read_json(path: PathBuf) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("a file")).expect("JSON")
}

#[test]
fn the_pseudo_language_changes_every_letter_and_keeps_placeholders_and_components() {
    let english = r#"{
        "title": "Ferrix",
        "greeting": "Hello, {{ name }}!",
        "merge": { "button": "Merge <b>now</b>" }
    }"#;
    let (locales, out) = directories("pseudo", &[("en.json", english)]);

    translations::generate(&locales, &out, true).expect("generated code");

    let pseudo = read_json(out.join("locales/en-XA.json"));
    assert_eq!(pseudo["title"], "[Ƒéŕŕîẋ···]");
    assert_eq!(pseudo["greeting"], "[Ĥéļļö, {{ name }}!··]");
    assert_eq!(pseudo["merge"]["button"], "[Ṁéŕĝé <b>ñöŵ</b>····]");
    assert_eq!(
        read_json(out.join("locales/en.json")),
        read_json(locales.join("en.json"))
    );
}

#[test]
fn without_the_pseudo_language_only_the_translation_files_are_used() {
    let (locales, out) = directories(
        "no-pseudo",
        &[
            ("en.json", r#"{ "title": "Ferrix" }"#),
            ("README.md", "Not a language"),
        ],
    );

    translations::generate(&locales, &out, false).expect("generated code");

    assert!(!out.join("locales/en-XA.json").exists());
    let module = fs::read_to_string(out.join("i18n/mod.rs")).expect("the module");
    assert!(!module.contains("en_XA"), "{module}");
    assert!(!module.contains("README"), "{module}");
}

#[test]
fn the_pseudo_language_rejects_texts_that_it_cannot_change() {
    // A range, whose conditions must not be changed like a text.
    let english = r#"{ "commits": [["No commits", 0], ["{{ count }} commits", "_"]] }"#;
    let (locales, out) = directories("range", &[("en.json", english)]);

    let error = translations::generate(&locales, &out, true)
        .expect_err("an error")
        .to_string();

    assert!(error.contains("pseudo-language"), "{error}");
}

#[test]
fn a_key_that_another_language_lacks_is_rejected() {
    let (locales, out) = directories(
        "missing-key",
        &[
            ("en.json", r#"{ "title": "Ferrix", "merge": "Merge" }"#),
            ("de.json", r#"{ "title": "Ferrix" }"#),
        ],
    );

    let error = translations::generate(&locales, &out, false)
        .expect_err("an error")
        .to_string();

    assert!(error.contains("merge"), "{error}");
    assert!(error.contains("de"), "{error}");
}

#[test]
fn a_key_that_english_lacks_is_rejected() {
    let (locales, out) = directories(
        "surplus-key",
        &[
            ("en.json", r#"{ "title": "Ferrix" }"#),
            (
                "de.json",
                r#"{ "title": "Ferrix", "merge": "Zusammenführen" }"#,
            ),
        ],
    );

    let error = translations::generate(&locales, &out, false)
        .expect_err("an error")
        .to_string();

    assert!(error.contains("merge"), "{error}");
}
