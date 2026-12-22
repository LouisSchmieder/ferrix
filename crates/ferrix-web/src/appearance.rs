//! Theme and mode: their values, the island that switches them, and the script that applies the
//! stored choice before the first paint. `style/main.css` reads the attributes of `<html>`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// A choice that is kept in `localStorage` and applied as an attribute of `<html>`.
trait Setting: Copy + Default + PartialEq + 'static {
    /// Every value, the default first.
    const ALL: &'static [Self];
    /// The key in `localStorage`.
    const KEY: &'static str;
    /// The attribute of `<html>`, which is missing for the default.
    const ATTRIBUTE: &'static str;

    fn as_str(self) -> &'static str;

    /// The value that the text names; anything else, also nothing, is the default. Only the
    /// browser reads values.
    #[cfg(any(feature = "hydrate", test))]
    fn parse(text: Option<&str>) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|value| Some(value.as_str()) == text)
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Theme {
    #[default]
    Standard,
    HighContrast,
}

impl Setting for Theme {
    const ALL: &'static [Self] = &[Self::Standard, Self::HighContrast];
    const KEY: &'static str = "ferrix-theme";
    const ATTRIBUTE: &'static str = "data-theme";

    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::HighContrast => "high-contrast",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    /// Follows the device.
    #[default]
    System,
    Light,
    Dark,
}

impl Setting for Mode {
    const ALL: &'static [Self] = &[Self::System, Self::Light, Self::Dark];
    const KEY: &'static str = "ferrix-mode";
    const ATTRIBUTE: &'static str = "data-mode";

    fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// The script for the `<head>`. It sets the attribute of each setting whose stored value is valid
/// and not the default, and leaves it out if `localStorage` is refused.
#[cfg(feature = "ssr")]
pub(crate) fn apply_script() -> String {
    format!(
        "(function(){{var root=document.documentElement;{}{}}})();",
        apply_statement::<Theme>(),
        apply_statement::<Mode>()
    )
}

#[cfg(feature = "ssr")]
fn apply_statement<S: Setting>() -> String {
    let values: Vec<String> = S::ALL
        .iter()
        .skip(1)
        .map(|value| format!("\"{}\"", value.as_str()))
        .collect();
    format!(
        "try{{var value=localStorage.getItem(\"{}\");if([{}].indexOf(value)>=0)root.setAttribute(\"{}\",value)}}catch(error){{}}",
        S::KEY,
        values.join(","),
        S::ATTRIBUTE
    )
}

/// The texts of [`AppearanceSwitcher`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct AppearanceSwitcherTexts {
    theme: String,
    theme_standard: String,
    theme_high_contrast: String,
    mode: String,
    mode_system: String,
    mode_light: String,
    mode_dark: String,
}

#[cfg(feature = "ssr")]
impl AppearanceSwitcherTexts {
    pub(crate) fn new(locale: crate::translations::Locale) -> Self {
        use crate::translations::i18n::td_string;
        Self {
            theme: td_string!(locale, appearance.theme).to_string(),
            theme_standard: td_string!(locale, appearance.theme_standard).to_string(),
            theme_high_contrast: td_string!(locale, appearance.theme_high_contrast).to_string(),
            mode: td_string!(locale, appearance.mode).to_string(),
            mode_system: td_string!(locale, appearance.mode_system).to_string(),
            mode_light: td_string!(locale, appearance.mode_light).to_string(),
            mode_dark: td_string!(locale, appearance.mode_dark).to_string(),
        }
    }
}

/// Switches theme and mode independently, and keeps the choice in `localStorage`.
#[island]
pub(crate) fn AppearanceSwitcher(texts: AppearanceSwitcherTexts) -> impl IntoView {
    // Hidden until it runs in the browser, because without JavaScript it would do nothing.
    let ready = RwSignal::new(false);
    // Effects do not run on the server.
    Effect::new(move |_| ready.set(true));
    view! {
        <div class="flex items-center gap-4" hidden=move || !ready.get()>
            {select::<Theme>(
                texts.theme,
                view! {
                    <option value=Theme::Standard.as_str()>{texts.theme_standard}</option>
                    <option value=Theme::HighContrast.as_str()>{texts.theme_high_contrast}</option>
                },
            )}
            {select::<Mode>(
                texts.mode,
                view! {
                    <option value=Mode::System.as_str()>{texts.mode_system}</option>
                    <option value=Mode::Light.as_str()>{texts.mode_light}</option>
                    <option value=Mode::Dark.as_str()>{texts.mode_dark}</option>
                },
            )}
        </div>
    }
}

/// A native `<select>`, which mouse, keyboard and screen readers can use without code of ours.
fn select<S: Setting>(label: String, options: impl IntoView) -> impl IntoView {
    let element = NodeRef::<leptos::html::Select>::new();
    // Shows the value that the script in the `<head>` applied, once the element exists.
    Effect::new(move |_| {
        #[cfg(feature = "hydrate")]
        if let Some(element) = element.get() {
            element.set_value(browser::current::<S>().as_str());
        }
    });
    let change = move |_| {
        #[cfg(feature = "hydrate")]
        if let Some(element) = element.get() {
            browser::choose(S::parse(Some(&element.value())));
        }
    };
    view! {
        <label class="flex items-center gap-2 text-sm text-text-muted">
            {label}
            <select
                node_ref=element
                on:change=change
                class="h-9 rounded-md border border-border-strong bg-panel px-2 text-text"
            >
                {options}
            </select>
        </label>
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    use super::Setting;

    fn root() -> Option<web_sys::Element> {
        web_sys::window()?.document()?.document_element()
    }

    /// The value that the script in the `<head>` applied.
    pub(super) fn current<S: Setting>() -> S {
        S::parse(
            root()
                .and_then(|root| root.get_attribute(S::ATTRIBUTE))
                .as_deref(),
        )
    }

    /// Applies the value and stores it. Errors leave the page as it is: without `localStorage`,
    /// the choice applies until the next page load.
    pub(super) fn choose<S: Setting>(value: S) {
        if let Some(root) = root() {
            let _ = if value == S::default() {
                root.remove_attribute(S::ATTRIBUTE)
            } else {
                root.set_attribute(S::ATTRIBUTE, value.as_str())
            };
        }
        if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok()?) {
            let _ = storage.set_item(S::KEY, value.as_str());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_unknown_value_is_the_default() {
        assert_eq!(Theme::parse(None), Theme::Standard);
        assert_eq!(Theme::parse(Some("High-Contrast")), Theme::Standard);
        assert_eq!(Mode::parse(Some("")), Mode::System);
        assert_eq!(Mode::parse(Some("dark ")), Mode::System);
    }

    #[test]
    fn every_value_is_found_by_its_name() {
        for &theme in Theme::ALL {
            assert_eq!(Theme::parse(Some(theme.as_str())), theme);
        }
        for &mode in Mode::ALL {
            assert_eq!(Mode::parse(Some(mode.as_str())), mode);
        }
    }

    #[test]
    fn the_defaults_come_first() {
        assert_eq!(Theme::ALL.first(), Some(&Theme::default()));
        assert_eq!(Mode::ALL.first(), Some(&Mode::default()));
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn the_script_applies_only_valid_values_that_are_not_the_default() {
        assert_eq!(
            apply_script(),
            "(function(){var root=document.documentElement;\
            try{var value=localStorage.getItem(\"ferrix-theme\");\
            if([\"high-contrast\"].indexOf(value)>=0)root.setAttribute(\"data-theme\",value)}catch(error){}\
            try{var value=localStorage.getItem(\"ferrix-mode\");\
            if([\"light\",\"dark\"].indexOf(value)>=0)root.setAttribute(\"data-mode\",value)}catch(error){}\
            })();"
        );
    }
}
