//! The foundations: the design tokens of `main.css`, one page for each kind. A test fails if a token
//! is not shown, or if a colour does not reach its contrast.

use std::collections::BTreeMap;

use ferrix_web::components::{Button, ButtonVariant, Table};
use leptos::prelude::*;

use crate::examples::{Component, Example};

/// The styles of the product, whose tokens the pages show.
const STYLESHEET: &str = include_str!("../../ferrix-web/style/main.css");

pub(crate) fn foundations() -> Component {
    Component {
        name: "Foundations",
        slug: "foundations",
        examples: vec![
            Example {
                slug: "colours",
                title: "Colours",
                view: || colours().into_any(),
            },
            Example {
                slug: "contrast",
                title: "Contrast",
                view: || contrasts().into_any(),
            },
            Example {
                slug: "type",
                title: "Type",
                view: || typography().into_any(),
            },
            Example {
                slug: "spacing",
                title: "Spacing",
                view: || spacing().into_any(),
            },
            Example {
                slug: "radii",
                title: "Radii",
                view: || radii().into_any(),
            },
            Example {
                slug: "shadows",
                title: "Shadows",
                view: || shadows().into_any(),
            },
            Example {
                slug: "focus",
                title: "Focus",
                view: || focus().into_any(),
            },
            Example {
                slug: "motion",
                title: "Motion",
                view: || motion().into_any(),
            },
        ],
    }
}

/// A colour in sRGB, with channels from 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl Color {
    /// Reads a colour such as `#0b0b0b`, the only notation that the tokens use.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.trim().strip_prefix('#')?;
        if digits.len() != 6 {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self { red, green, blue })
    }

    /// The relative luminance as WCAG defines it.
    fn luminance(self) -> f64 {
        let channel = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.red) + 0.7152 * channel(self.green) + 0.0722 * channel(self.blue)
    }
}

/// The contrast of two colours as WCAG defines it, from 1 to 21, in either order.
pub fn contrast(first: Color, second: Color) -> f64 {
    let (first, second) = (first.luminance(), second.luminance());
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// What a colour is for, which decides how much contrast it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContrastKind {
    /// Text of any size.
    Text,
    /// A shape that someone has to recognise, such as the edge of a field or the focus.
    Shape,
    /// A line that only divides a page. The standard theme has no limit for it.
    Divider,
}

impl ContrastKind {
    /// The limit of the standard theme, that of WCAG 2.2 AA.
    pub fn standard(self) -> f64 {
        match self {
            Self::Text => 4.5,
            Self::Shape => 3.0,
            Self::Divider => 1.0,
        }
    }

    /// The limit of the theme with high contrast.
    pub fn high_contrast(self) -> f64 {
        match self {
            Self::Text => 7.0,
            Self::Shape | Self::Divider => 5.0,
        }
    }
}

/// A colour with every background on which components may use it, named without `color-`.
pub struct ContrastPair {
    pub foreground: &'static str,
    pub backgrounds: &'static [&'static str],
    pub kind: ContrastKind,
}

const fn pair(
    foreground: &'static str,
    backgrounds: &'static [&'static str],
    kind: ContrastKind,
) -> ContrastPair {
    ContrastPair {
        foreground,
        backgrounds,
        kind,
    }
}

const SURFACES: &[&str] = &["page", "panel", "panel-subtle", "hover"];

const STATUS_BACKGROUNDS: &[&str] = &["success-bg", "failure-bg", "pending-bg", "info-bg"];

/// Every combination of colours that components may use. The edge of a control counts against the
/// surface around it, not against the control itself, whose background changes under the pointer.
pub const CONTRASTS: &[ContrastPair] = &[
    pair("text", SURFACES, ContrastKind::Text),
    pair("text-muted", SURFACES, ContrastKind::Text),
    pair("accent", SURFACES, ContrastKind::Text),
    pair("accent", &["accent-soft"], ContrastKind::Text),
    pair(
        "accent-fg",
        &["accent-bg", "accent-bg-hover"],
        ContrastKind::Text,
    ),
    pair("accent-bg", SURFACES, ContrastKind::Shape),
    pair("focus", SURFACES, ContrastKind::Shape),
    pair("focus", STATUS_BACKGROUNDS, ContrastKind::Shape),
    pair(
        "border-strong",
        &["page", "panel", "panel-subtle"],
        ContrastKind::Shape,
    ),
    pair(
        "border",
        &["page", "panel", "panel-subtle"],
        ContrastKind::Divider,
    ),
    pair("success-fg", &["success-bg"], ContrastKind::Text),
    pair("success-fg", SURFACES, ContrastKind::Text),
    pair(
        "failure-fg",
        &["failure-bg", "failure-bg-hover"],
        ContrastKind::Text,
    ),
    pair("failure-fg", SURFACES, ContrastKind::Text),
    pair("pending-fg", &["pending-bg"], ContrastKind::Text),
    pair("pending-fg", SURFACES, ContrastKind::Text),
    pair("info-fg", &["info-bg"], ContrastKind::Text),
    pair("info-fg", SURFACES, ContrastKind::Text),
    pair("neutral-fg", &["neutral-bg"], ContrastKind::Text),
    pair("text", STATUS_BACKGROUNDS, ContrastKind::Text),
    pair("accent", STATUS_BACKGROUNDS, ContrastKind::Text),
    pair("brand", &["page", "panel"], ContrastKind::Shape),
];

/// The declarations of a block in `main.css`, which starts with the line `start`: name without the
/// dashes, and value.
fn declarations(start: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
    STYLESHEET
        .split_once(start)
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(block, _)| block)
        .unwrap_or_default()
        .lines()
        .take_while(|line| line.trim() != "}")
        .filter_map(|line| line.trim().strip_prefix("--")?.split_once(':'))
        .map(|(name, value)| (name, value.trim().trim_end_matches(';')))
}

const STANDARD: &str = "@theme static {";
const HIGH_CONTRAST: &str = ":root[data-theme=\"high-contrast\"] {";

/// The colours of a theme in one mode, by their names without `color-`. One that cannot be read is
/// `None`, so that it does not pass for the colour of the standard theme.
pub fn tokens(high_contrast: bool, dark: bool) -> BTreeMap<&'static str, Option<Color>> {
    let overrides = high_contrast
        .then(|| declarations(HIGH_CONTRAST))
        .into_iter()
        .flatten();
    declarations(STANDARD)
        .chain(overrides)
        .filter_map(|(name, value)| {
            // `--color-*` only removes the colours of Tailwind.
            let name = name.strip_prefix("color-").filter(|name| *name != "*")?;
            let variants = value
                .strip_prefix("light-dark(")
                .and_then(|value| value.strip_suffix(')'))
                .and_then(|value| value.split_once(','));
            let value = match variants {
                Some((_, value)) if dark => value,
                Some((value, _)) => value,
                None => value,
            };
            Some((name, Color::parse(value)))
        })
        .collect()
}

/// The value of a token of the standard theme as `main.css` has it.
fn value(token: &str) -> &'static str {
    declarations(STANDARD)
        .find(|(name, _)| *name == token)
        .map(|(_, value)| value)
        .unwrap_or_default()
}

/// The names of the colours, and what each one is for.
const COLOURS: &[(&str, &[(&str, &str)])] = &[
    (
        "Surfaces",
        &[
            ("color-page", "Behind everything"),
            ("color-panel", "Cards, fields, menus and dialogs"),
            ("color-panel-subtle", "A quiet part of a panel"),
            ("color-hover", "Under the pointer"),
        ],
    ),
    (
        "Text and lines",
        &[
            ("color-text", "Text"),
            ("color-text-muted", "Less important text"),
            ("color-border", "Divides, says nothing"),
            ("color-border-strong", "The edge of a field"),
        ],
    ),
    (
        "Accent",
        &[
            ("color-accent", "Links and the current tab"),
            ("color-accent-bg", "The main button"),
            ("color-accent-bg-hover", "The main button under the pointer"),
            ("color-accent-fg", "Text on the main button"),
            ("color-accent-soft", "Behind an avatar"),
            ("color-focus", "The keyboard focus"),
            ("color-brand", "Only the logo"),
        ],
    ),
    (
        "Status",
        &[
            ("color-success-fg", "Passed"),
            ("color-success-bg", "Behind Passed"),
            ("color-failure-fg", "Failed, and errors"),
            ("color-failure-bg", "Behind Failed"),
            (
                "color-failure-bg-hover",
                "A danger button under the pointer",
            ),
            ("color-pending-fg", "Running, and warnings"),
            ("color-pending-bg", "Behind Running"),
            ("color-info-fg", "Information"),
            ("color-info-bg", "Behind information"),
            ("color-neutral-fg", "No status, such as Draft"),
            ("color-neutral-bg", "Behind Draft"),
        ],
    ),
];

fn colours() -> impl IntoView {
    let groups = COLOURS
        .iter()
        .map(|(group, colours)| {
            let colours = colours
                .iter()
                .map(|(token, purpose)| {
                    view! {
                        <li class="book-swatch">
                            <span
                                class="book-swatch-colour"
                                style=format!("background-color: var(--{token})")
                            ></span>
                            <code>{*token}</code>
                            <span class="book-note">{*purpose}</span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <p class="book-group">{*group}</p>
                <ul class="book-swatches">{colours}</ul>
            }
        })
        .collect_view();
    view! {
        <div class="book-foundation">
            <p class="book-note">
                "In the theme and mode chosen above. Colour is left to status; everything else is grey."
            </p>
            {groups}
        </div>
    }
}

/// The lowest contrast of the pair in a theme and mode, rounded down, so that it never looks better
/// than it is.
fn lowest(pair: &ContrastPair, high_contrast: bool, dark: bool) -> String {
    let tokens = tokens(high_contrast, dark);
    let color = |name| tokens.get(name).copied().flatten();
    pair.backgrounds
        .iter()
        .map(|background| Some(contrast(color(pair.foreground)?, color(background)?)))
        // Nothing rather than a value that leaves out a background.
        .collect::<Option<Vec<f64>>>()
        .and_then(|contrasts| contrasts.into_iter().reduce(f64::min))
        .map(|value| format!("{:.1}", (value * 10.0).floor() / 10.0))
        .unwrap_or_default()
}

fn contrasts() -> impl IntoView {
    let rows = CONTRASTS
        .iter()
        .map(|pair| {
            let limit = |value: f64| {
                if value > 1.0 {
                    value.to_string()
                } else {
                    "–".to_owned()
                }
            };
            view! {
                <tr>
                    <td>
                        <code>{pair.foreground}</code>
                    </td>
                    <td>{pair.backgrounds.join(", ")}</td>
                    <td>{limit(pair.kind.standard())}</td>
                    <td>{lowest(pair, false, false)}</td>
                    <td>{lowest(pair, false, true)}</td>
                    <td>{limit(pair.kind.high_contrast())}</td>
                    <td>{lowest(pair, true, false)}</td>
                    <td>{lowest(pair, true, true)}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="book-foundation">
            <p class="book-note">
                "The lowest contrast over the backgrounds. The limits of the standard theme are those of WCAG 2.2 AA; the theme with high contrast has higher ones."
            </p>
            <Table label="Contrast of the colours">
                <thead>
                    <tr>
                        <th rowspan="2" scope="col">"Colour"</th>
                        <th rowspan="2" scope="col">"On"</th>
                        <th colspan="3" scope="colgroup">"Standard"</th>
                        <th colspan="3" scope="colgroup">"High contrast"</th>
                    </tr>
                    <tr>
                        <th scope="col">"Limit"</th>
                        <th scope="col">"Light"</th>
                        <th scope="col">"Dark"</th>
                        <th scope="col">"Limit"</th>
                        <th scope="col">"Light"</th>
                        <th scope="col">"Dark"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </Table>
        </div>
    }
}

/// A row with the name of a token, its value and a sample.
fn row(token: &'static str, note: String, sample: impl IntoView) -> impl IntoView {
    view! {
        <li class="book-token">
            <span class="book-token-name">
                <code>{token}</code>
                <span class="book-note">{note}</span>
            </span>
            {sample}
        </li>
    }
}

fn typography() -> impl IntoView {
    let sizes = [
        ("text-2xl", "The title of a page"),
        ("text-xl", "The title of a dialog"),
        ("text-lg", "The title of a section"),
        ("text-base", "Text and controls"),
        ("text-sm", "Help and table headings"),
        ("text-xs", "Badges"),
    ]
    .map(|(token, purpose)| {
        let mut style = format!("font-size: var(--{token})");
        for property in ["line-height", "letter-spacing"] {
            if !value(&format!("{token}--{property}")).is_empty() {
                style.push_str(&format!("; {property}: var(--{token}--{property})"));
            }
        }
        if ["text-2xl", "text-xl", "text-lg"].contains(&token) {
            style.push_str("; font-weight: var(--font-weight-semibold)");
        }
        row(
            token,
            format!("{} · {purpose}", value(token)),
            view! { <span style=style>"Show failed tests in the merge request"</span> },
        )
    });
    let weights = [
        (
            "font-weight-medium",
            "Labels, buttons and links to the current page",
        ),
        ("font-weight-semibold", "Titles"),
    ]
    .map(|(token, purpose)| {
        row(
            token,
            format!("{} · {purpose}", value(token)),
            view! { <span style=format!("font-weight: var(--{token})")>"2 tests failed"</span> },
        )
    });
    let families = [
        ("font-sans", "The font of the system"),
        ("font-mono", "Code, branches and commits"),
    ]
    .map(|(token, purpose)| {
        row(
            token,
            purpose.to_owned(),
            view! { <span style=format!("font-family: var(--{token})")>"feat/failed-tests 3e0b687"</span> },
        )
    });
    view! {
        <ul class="book-foundation book-tokens">
            {sizes.into_iter().collect_view()} {weights.into_iter().collect_view()} {families.into_iter().collect_view()}
        </ul>
    }
}

fn spacing() -> impl IntoView {
    let steps = [
        (1, "Icon and text"),
        (2, "Parts of a control"),
        (3, "Inside a field"),
        (4, "Fields of a form"),
        (6, "Inside a card or dialog"),
        (8, "Parts of a page"),
    ]
    .map(|(step, purpose)| {
        view! {
            <li class="book-token">
                <span class="book-token-name">
                    <code>{format!("p-{step}, gap-{step}")}</code>
                    <span class="book-note">{format!("{}px · {purpose}", step * 4)}</span>
                </span>
                <span
                    class="book-bar"
                    style=format!("width: calc(var(--spacing) * {step})")
                ></span>
            </li>
        }
    });
    view! {
        <div class="book-foundation">
            <p class="book-note">
                "Every distance is a multiple of " <code>"spacing"</code>
                {format!(", which is {}.", value("spacing"))}
            </p>
            <ul class="book-tokens">{steps.into_iter().collect_view()}</ul>
        </div>
    }
}

/// Boxes side by side that each show one token.
fn boxes(
    tokens: &'static [(&'static str, &'static str)],
    property: &'static str,
    show_value: bool,
) -> impl IntoView {
    let boxes = tokens
        .iter()
        .map(|(token, purpose)| {
            view! {
                <li class="book-box" style=format!("{property}: var(--{token})")>
                    <code>{*token}</code>
                    {show_value.then(|| view! { <span>{value(token)}</span> })}
                    <span class="book-note">{*purpose}</span>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="book-foundation book-boxes">{boxes}</ul> }
}

fn radii() -> impl IntoView {
    boxes(
        &[
            ("radius-sm", "Badges and entries of a menu"),
            ("radius-md", "Buttons and fields"),
            ("radius-lg", "Cards, menus and dialogs"),
        ],
        "border-radius",
        true,
    )
}

fn shadows() -> impl IntoView {
    view! {
        <div class="book-foundation">
            <p class="book-note">"The theme with high contrast has none; its borders are stronger instead."</p>
            {boxes(
                &[
                    ("shadow-sm", "Buttons, fields and cards"),
                    ("shadow-lg", "Menus and dialogs, which lie above the page"),
                ],
                "box-shadow",
                false,
            )}
        </div>
    }
}

fn focus() -> impl IntoView {
    view! {
        <div class="book-foundation">
            <p class="book-note">
                "An outline in " <code>"color-focus"</code> ", " <code>"focus-width"</code>
                {format!(" ({}) wide and ", value("focus-width"))} <code>"focus-offset"</code>
                {format!(" ({}) away. ", value("focus-offset"))}
                "It shows for the keyboard only; move through the buttons with Tab."
            </p>
            <div class="book-row">
                <span class="book-focus">"Always shown here"</span>
                <Button variant=ButtonVariant::Primary>"Merge"</Button>
                <Button>"Cancel"</Button>
            </div>
        </div>
    }
}

fn motion() -> impl IntoView {
    let durations = [
        ("transition-duration-fast", "Pressing"),
        ("transition-duration-normal", "Hover and colours"),
        ("transition-duration-slow", "Menus, dialogs and switches"),
    ]
    .map(|(token, purpose)| {
        row(
            token,
            format!("{} · {purpose}", value(token)),
            view! {
                <span class="book-track">
                    <span
                        class="book-dot"
                        style=format!("transition-duration: var(--{token})")
                    ></span>
                </span>
            },
        )
    });
    view! {
        <div class="book-foundation book-motion">
            <p class="book-note">
                "Every transition uses " <code>"ease-out"</code>
                ", which starts fast and ends gently. With reduced motion in the settings of the system, nothing moves gradually."
            </p>
            <label class="book-move">
                <input type="checkbox"/>
                "Move the dots"
            </label>
            <ul class="book-tokens">{durations.into_iter().collect_view()}</ul>
        </div>
    }
}
