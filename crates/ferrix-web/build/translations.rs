//! Part of `build.rs`, in a file of its own so that `tests/translations.rs` can use it.

use std::error::Error;
use std::fs;
use std::path::Path;

use leptos_i18n_build::options::CodegenOptions;
use leptos_i18n_build::{Config, ParseOptions, TranslationsInfos};
use serde_json::Value;

/// The language whose file defines the keys. The other languages follow it.
const ENGLISH: &str = "en";
/// Generated from the English texts, so that untranslated and cut-off texts stand out.
const PSEUDO: &str = "en-XA";
/// The only exception to the workspace lints, for code that we do not write: the generated module
/// contains functions and imports that Ferrix does not use, and parses its fixed language names
/// with `expect`. See ADR-0014.
const GENERATED_CODE_LINTS: &str = "#![allow(dead_code, unused_imports, clippy::expect_used)]";

/// Writes the module `i18n` to `out/i18n/mod.rs`, with one language for every file in `locales`
/// and, if `pseudo` is set, the pseudo-language. Fails if the files do not have the same keys,
/// about which `leptos_i18n_build` only warns.
pub fn generate(locales: &Path, out: &Path, pseudo: bool) -> Result<(), Box<dyn Error>> {
    // A copy, so that the pseudo-language never lands among the translation files.
    let staged = out.join("locales");
    if staged.exists() {
        fs::remove_dir_all(&staged)?;
    }
    fs::create_dir_all(&staged)?;
    let mut languages = Vec::new();
    for entry in fs::read_dir(locales)? {
        let path = entry?.path();
        let (Some(name), Some(language)) = (path.file_name(), path.file_stem()) else {
            continue;
        };
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            fs::copy(&path, staged.join(name))?;
            languages.push(language.to_string_lossy().into_owned());
        }
    }
    if pseudo {
        let english = fs::read_to_string(locales.join(format!("{ENGLISH}.json")))?;
        let texts = pseudo_value(serde_json::from_str(&english)?)?;
        fs::write(
            staged.join(format!("{PSEUDO}.json")),
            serde_json::to_string_pretty(&texts)?,
        )?;
        languages.push(PSEUDO.to_owned());
    }
    languages.retain(|language| language != ENGLISH);
    languages.sort();

    let config = || -> Result<Config, Box<dyn Error>> {
        Ok(Config::new(ENGLISH)?
            .add_locales(&languages)?
            .locales_path(staged.to_string_lossy().into_owned())
            // For `td_string!`, which renders a text as a string.
            .parse_options(ParseOptions::default().interpolate_display(true)))
    };
    // `TranslationsInfos` keeps its diagnostics private, the parser does not.
    let parsed = leptos_i18n_parser::parse_locales::parse_locales(None, config()?)?;
    let (errors, warnings) = parsed.diag.borrow();
    let problems: Vec<String> = errors
        .iter()
        .map(ToString::to_string)
        .chain(warnings.iter().map(ToString::to_string))
        .collect();
    if !problems.is_empty() {
        return Err(format!(
            "the translation files are not consistent:\n{}",
            problems.join("\n")
        )
        .into());
    }

    let options = CodegenOptions::new().top_level_attributes(Some(GENERATED_CODE_LINTS.parse()?));
    TranslationsInfos::parse(config()?)?
        .generate_i18n_module_with_options(out.join("i18n"), options)?;
    Ok(())
}

fn pseudo_value(value: Value) -> Result<Value, Box<dyn Error>> {
    match value {
        Value::String(text) => Ok(Value::String(pseudo_text(&text))),
        Value::Object(entries) => Ok(Value::Object(
            entries
                .into_iter()
                .map(|(key, value)| Ok((key, pseudo_value(value)?)))
                .collect::<Result<_, Box<dyn Error>>>()?,
        )),
        // Ranges, which mix texts with conditions that must stay as they are.
        _ => Err("the pseudo-language supports only texts and objects of texts".into()),
    }
}

/// Accents every letter, keeps `{{ placeholders }}` and `<components>`, brackets the text and
/// makes it about 40 % longer.
fn pseudo_text(text: &str) -> String {
    let mut pseudo = String::from("[");
    let mut letters: usize = 0;
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let kept = if rest.starts_with("{{") {
            rest.find("}}").map(|end| end + 2)
        } else if first == '<' {
            rest.find('>').map(|end| end + 1)
        } else {
            None
        };
        if let Some((part, after)) = kept.and_then(|length| rest.split_at_checked(length)) {
            pseudo.push_str(part);
            rest = after;
            continue;
        }
        if first.is_ascii_alphabetic() {
            letters += 1;
        }
        pseudo.push(accent(first));
        rest = rest.get(first.len_utf8()..).unwrap_or_default();
    }
    pseudo.extend(std::iter::repeat_n('·', (letters * 2).div_ceil(5)));
    pseudo.push(']');
    pseudo
}

fn accent(letter: char) -> char {
    const PLAIN: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const ACCENTED: &str = "áƀçðéƒĝĥîĵķļɱñöþǫŕšţûṽŵẋýžÅƁÇÐÉƑĜĤÎĴĶĻṀÑÖÞǪŔŠŢÛṼŴẊÝŽ";
    PLAIN
        .chars()
        .zip(ACCENTED.chars())
        .find(|(plain, _)| *plain == letter)
        .map_or(letter, |(_, accented)| accented)
}
