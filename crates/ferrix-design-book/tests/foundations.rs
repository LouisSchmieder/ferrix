//! The foundations of the design book: every design token of `main.css` is shown, and the colours
//! reach the contrast that `docs/architecture.md` asks for.

#![allow(clippy::expect_used, clippy::panic)]

use ferrix_design_book::examples::components;
use ferrix_design_book::foundations::{CONTRASTS, Color, contrast, tokens};
use leptos::prelude::*;

const STYLESHEET: &str = include_str!("../../ferrix-web/style/main.css");

/// The HTML of every page of the foundations.
fn foundations() -> String {
    let foundations = components()
        .into_iter()
        .find(|component| component.slug == "foundations")
        .expect("the foundations");
    let owner = Owner::new();
    owner.with(|| {
        foundations
            .examples
            .iter()
            .map(|example| (example.view)().to_html())
            .collect()
    })
}

/// The names of the tokens that `main.css` defines in `@theme`, read line by line.
fn defined_tokens() -> Vec<&'static str> {
    let names: Vec<&str> = STYLESHEET
        .lines()
        .skip_while(|line| !line.starts_with("@theme"))
        .take_while(|line| *line != "}")
        .filter_map(|line| line.trim().strip_prefix("--"))
        .filter_map(|line| line.split_once(':'))
        .map(|(name, _)| name)
        // `--color-*` only removes the values of Tailwind, and `--text-xl--line-height` belongs to
        // `--text-xl`.
        .filter(|name| !name.contains('*') && !name.contains("--"))
        .collect();
    assert!(names.contains(&"color-page"), "{names:?}");
    names
}

#[test]
fn every_token_is_shown() {
    let html = foundations();

    let missing: Vec<&str> = defined_tokens()
        .into_iter()
        // What Tailwind uses for a transition without a duration of its own, one of the shown ones.
        .filter(|name| !name.starts_with("default-transition"))
        .filter(|name| {
            // The stylesheet of the design book uses these; every other sample names its token.
            let in_stylesheet = name.starts_with("focus-") || *name == "ease-out";
            let sample = in_stylesheet || html.contains(&format!("var(--{name})"));
            !sample || !html.contains(&format!("<code>{name}</code>"))
        })
        .collect();

    assert!(
        missing.is_empty(),
        "the foundations in the design book do not show these tokens: {missing:?}"
    );
}

#[test]
fn the_contrast_follows_the_formula_of_wcag() {
    let color = |hex| Color::parse(hex).expect("a colour");

    // Known pairs: the largest contrast, none, and the lightest grey that passes 4.5:1 on white.
    for (first, second, expected) in [
        ("#000000", "#ffffff", 21.0),
        ("#336699", "#336699", 1.0),
        ("#767676", "#ffffff", 4.54),
        ("#ffffff", "#767676", 4.54),
        ("#ff0000", "#ffffff", 4.0),
    ] {
        let actual = contrast(color(first), color(second));
        assert!(
            (actual - expected).abs() < 0.005,
            "{first} on {second}: {actual} instead of {expected}"
        );
    }
}

#[test]
fn every_colour_reaches_its_contrast_in_both_themes_light_and_dark() {
    let mut failures = Vec::new();
    for pair in CONTRASTS {
        for (variant, minimum) in [
            ("standard, light", pair.kind.standard()),
            ("standard, dark", pair.kind.standard()),
            ("high contrast, light", pair.kind.high_contrast()),
            ("high contrast, dark", pair.kind.high_contrast()),
        ] {
            let tokens = tokens(variant.starts_with("high"), variant.ends_with("dark"));
            let color = |name: &str| {
                tokens
                    .get(name)
                    .copied()
                    .flatten()
                    .unwrap_or_else(|| panic!("no readable colour {name} in {variant}"))
            };
            for background in pair.backgrounds {
                let actual = contrast(color(pair.foreground), color(background));
                if actual < minimum {
                    failures.push(format!(
                        "{} on {background}: {actual:.2} instead of {minimum} in {variant}",
                        pair.foreground
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn the_table_shows_the_lowest_contrast_in_each_theme_and_mode() {
    let html = foundations();

    let values = |name: &str| -> Vec<&str> {
        html.split("<tr")
            .find(|row| row.contains(&format!("<code>{name}</code>")))
            .expect("the row of the colour")
            .split("<td>")
            .skip(3)
            .filter_map(|cell| cell.split("</td>").next())
            .collect()
    };
    // `hover` is the background with the lowest contrast: #6c6c6c on #f1f1f1, #989898 on #242424,
    // #3b3b3b on #e3e3e3 and #d9d9d9 on #262626, each after the limit of its theme.
    assert_eq!(
        values("text-muted"),
        ["4.5", "4.6", "5.3", "7", "8.7", "10.7"]
    );
    // The lowest is on the first background in light, `page`, and on the last in dark, `panel`.
    assert_eq!(values("brand"), ["3", "4.0", "5.9", "5", "6.5", "7.0"]);
}

#[test]
fn the_limits_are_those_of_wcag_and_higher_in_the_theme_with_high_contrast() {
    use ferrix_design_book::foundations::ContrastKind::{Divider, Shape, Text};

    assert_eq!((Text.standard(), Text.high_contrast()), (4.5, 7.0));
    assert_eq!((Shape.standard(), Shape.high_contrast()), (3.0, 5.0));
    // A contrast is never below 1, so that is no limit.
    assert_eq!((Divider.standard(), Divider.high_contrast()), (1.0, 5.0));
}

#[test]
fn every_colour_that_has_to_stand_out_is_checked() {
    let unchecked: Vec<&str> = defined_tokens()
        .into_iter()
        .filter_map(|name| name.strip_prefix("color-"))
        .filter(|name| {
            !CONTRASTS
                .iter()
                .any(|pair| pair.foreground == *name || pair.backgrounds.contains(name))
        })
        .collect();

    assert!(
        unchecked.is_empty(),
        "no contrast is checked for {unchecked:?}"
    );
}

#[test]
fn the_theme_with_high_contrast_sets_every_colour() {
    let block = STYLESHEET
        .split_once("[data-theme=\"high-contrast\"] {")
        .expect("the theme with high contrast")
        .1;
    let block = block.split_once('}').expect("its end").0;

    let missing: Vec<&str> = defined_tokens()
        .into_iter()
        .filter(|name| name.starts_with("color-"))
        .filter(|name| !block.contains(&format!("--{name}:")))
        .collect();

    assert!(
        missing.is_empty(),
        "taken from the standard theme: {missing:?}"
    );
}
