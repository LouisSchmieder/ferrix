//! Generates the `i18n` module from `locales/`.
//!
//! - Debug builds add the pseudo-language `en-XA`, generated from `en.json`. Release builds,
//!   including the `wasm-release` profile, never contain it.
//! - With `CI` set, missing and surplus keys fail the build; `leptos_i18n_build` only warns.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use leptos_i18n_build::{Config, ParseOptions, TranslationsInfos};
use leptos_i18n_parser::parse_locales::error::Warning;
use serde_json::Value;

const DEFAULT: &str = "en";
/// The locales besides the default one.
const OTHER_LOCALES: &[&str] = &["de"];
const PSEUDO: &str = "en-XA";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=locales");
    println!("cargo::rerun-if-env-changed=CI");

    let ssr = std::env::var_os("CARGO_FEATURE_SSR").is_some();
    let library = std::env::var_os("CARGO_FEATURE_LIBRARY").is_some();
    // Without `library` the WASM translates nothing and needs no module.
    if !ssr && !library {
        return Ok(());
    }

    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let pseudo = std::env::var("PROFILE")? == "debug";
    let locales_dir = out.join("locales");
    copy_locales(Path::new("locales"), &locales_dir, pseudo)?;

    let config = || -> Result<Config, Box<dyn Error>> {
        let mut config = Config::new(DEFAULT)?;
        for locale in OTHER_LOCALES {
            config = config.add_locale(locale)?;
        }
        if pseudo {
            config = config.add_locale(PSEUDO)?;
        }
        // `td_string!` needs it; only the server renders texts to strings.
        let options = ParseOptions::default().interpolate_display(ssr);
        Ok(config.locales_path(locales_dir.to_string_lossy().into_owned()).parse_options(options))
    };

    let parsed = leptos_i18n_parser::parse_locales::parse_locales(None, config()?)?;
    let key_problems: Vec<String> = parsed
        .diag
        .warnings()
        .iter()
        .filter(|warning| matches!(warning, Warning::MissingKey { .. } | Warning::SurplusKey { .. }))
        .map(ToString::to_string)
        .collect();
    if std::env::var_os("CI").is_some() && !key_problems.is_empty() {
        return Err(key_problems.join("\n").into());
    }

    let infos = TranslationsInfos::parse(config()?)?;
    infos.emit_diagnostics();
    infos.generate_i18n_module(out.join("i18n"))?;
    if std::env::var_os("CARGO_FEATURE_DATAGEN").is_some() {
        // Only the locales and formatters that the translations use.
        infos.generate_data(out.join("baked_data"))?;
    }
    Ok(())
}

/// Copies the translation files and adds the pseudo-language, so that it never lands in `locales/`.
fn copy_locales(from: &Path, to: &Path, pseudo: bool) -> Result<(), Box<dyn Error>> {
    if to.exists() {
        fs::remove_dir_all(to)?;
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let path = entry?.path();
        if let Some(name) = path.file_name() {
            fs::copy(&path, to.join(name))?;
        }
    }
    if pseudo {
        let english: Value = serde_json::from_str(&fs::read_to_string(from.join("en.json"))?)?;
        let text = serde_json::to_string_pretty(&pseudo_value(english))?;
        fs::write(to.join(format!("{PSEUDO}.json")), text)?;
    }
    Ok(())
}

fn pseudo_value(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(pseudo_text(&text)),
        Value::Object(map) => Value::Object(map.into_iter().map(|(key, value)| (key, pseudo_value(value))).collect()),
        Value::Array(items) => Value::Array(items.into_iter().map(pseudo_value).collect()),
        other => other,
    }
}

/// Accents every letter, keeps `{{ variables }}` and `<components>`, brackets the text and makes it
/// about 40 % longer: untranslated, cut off and assembled texts stand out.
fn pseudo_text(text: &str) -> String {
    let mut out = String::from("[");
    let mut letters: usize = 0;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let skip = if rest.starts_with("{{") {
            rest.find("}}").map(|end| end + 2)
        } else if c == '<' {
            rest.find('>').map(|end| end + 1)
        } else {
            None
        };
        if let Some(len) = skip {
            out.push_str(&rest[..len]);
            rest = &rest[len..];
            continue;
        }
        if c.is_ascii_alphabetic() {
            letters += 1;
        }
        out.push(accent(c));
        rest = &rest[c.len_utf8()..];
    }
    for _ in 0..(letters * 2).div_ceil(5) {
        out.push('·');
    }
    out.push(']');
    out
}

fn accent(c: char) -> char {
    const PLAIN: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const ACCENTED: &str = "áƀçðéƒĝĥîĵķļɱñöþǫŕšţûṽŵẋýžÅƁÇÐÉƑĜĤÎĴĶĻṀÑÖÞǪŔŠŢÛṼŴẊÝŽ";
    PLAIN.chars().position(|p| p == c).and_then(|i| ACCENTED.chars().nth(i)).unwrap_or(c)
}
