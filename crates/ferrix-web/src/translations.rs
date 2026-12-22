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
            let mut parts = entry.split(';');
            let language = parts.next()?.trim();
            let weight = weight(parts)?;
            (!language.is_empty() && weight > 0.0).then_some((language, weight))
        })
        .collect();
    // Stable, so that languages of the same weight keep their order.
    languages.sort_by(|(_, first), (_, second)| second.total_cmp(first));
    languages
        .into_iter()
        .map(|(language, _)| language)
        .collect()
}

/// The value of the parameter `q`, 1 without one, or `None` if it is no number.
fn weight<'a>(parameters: impl Iterator<Item = &'a str>) -> Option<f32> {
    for parameter in parameters {
        let (name, value) = parameter.split_once('=').unwrap_or((parameter, ""));
        if name.trim().eq_ignore_ascii_case("q") {
            return value.trim().parse().ok();
        }
    }
    Some(1.0)
}

#[cfg(test)]
mod tests {
    use super::by_preference;

    #[test]
    fn languages_are_sorted_by_weight_which_is_1_without_one() {
        assert_eq!(by_preference("de;q=0.5, en, fr;q=0.9"), ["en", "fr", "de"]);
        assert_eq!(
            by_preference("a, b;q=0.5, c, d, e;q=0.5, f"),
            ["a", "c", "d", "f", "b", "e"]
        );
    }

    #[test]
    fn languages_that_the_client_refuses_are_left_out() {
        assert_eq!(by_preference("en-XA;q=0, en;q=0.1"), ["en"]);
        assert_eq!(by_preference("en-XA;q=high, en;q=0.1"), ["en"]);
    }

    #[test]
    fn the_weight_is_found_in_every_spelling() {
        assert_eq!(by_preference("de;Q=0, en;q=0.1"), ["en"]);
        assert_eq!(by_preference("de; q = 0, en;q=0.1"), ["en"]);
        assert_eq!(by_preference("en;q=0.1, de; q = 0.5"), ["de", "en"]);
        assert_eq!(by_preference("de;level=1;q=0, en;q=0.1"), ["en"]);
    }

    #[test]
    fn an_empty_header_names_no_language() {
        assert!(by_preference("").is_empty());
    }
}
