//! The texts of the pages, from the files in `locales/`. Islands get them as props, see ADR-0014.

use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::request::Parts;
use leptos::prelude::use_context;
use leptos_i18n::Locale as _;

// Written by `build.rs`.
include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));

pub(crate) use i18n::Locale;

/// The language that best matches the `Accept-Language` header of the request, or English.
pub(crate) fn request_locale() -> Locale {
    let parts = use_context::<Parts>();
    let header = parts
        .as_ref()
        .and_then(|parts| parts.headers.get(ACCEPT_LANGUAGE)?.to_str().ok())
        .unwrap_or_default();
    Locale::find_locale(&by_preference(header))
}

/// The languages of an `Accept-Language` header, the preferred first, without those of weight 0.
fn by_preference(header: &str) -> Vec<&str> {
    let mut languages: Vec<(&str, f32)> = header
        .split(',')
        .filter_map(|entry| {
            let (language, weight) = entry.split_once(';').unwrap_or((entry, ""));
            let weight = weight
                .trim()
                .strip_prefix("q=")
                .map_or(Ok(1.0), str::parse)
                .ok()?;
            (weight > 0.0).then_some((language.trim(), weight))
        })
        .collect();
    // Stable, so that languages of the same weight keep their order.
    languages.sort_by(|(_, first), (_, second)| second.total_cmp(first));
    languages
        .into_iter()
        .map(|(language, _)| language)
        .collect()
}
