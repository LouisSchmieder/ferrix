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
    let header = use_context::<Parts>()
        .and_then(|parts| {
            Some(
                parts
                    .headers
                    .get(ACCEPT_LANGUAGE)?
                    .to_str()
                    .ok()?
                    .to_owned(),
            )
        })
        .unwrap_or_default();
    // `find_locale` compares the languages in their order and ignores the weights.
    let accepted: Vec<&str> = header
        .split(',')
        .filter_map(|entry| entry.split(';').next())
        .map(str::trim)
        .collect();
    Locale::find_locale(&accepted)
}
