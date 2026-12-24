use leptos::prelude::*;

use super::spinner::SpinningIcon;

/// How prominent a [`Button`] or an [`IconButton`](super::IconButton) is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action of a page or dialog; at most one per view.
    Primary,
    /// Every other action.
    #[default]
    Secondary,
    /// An action that deletes or cannot be undone.
    Danger,
    /// Without an edge until the pointer is over it, for actions that should not stand out.
    Ghost,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => {
                "border-transparent bg-accent-bg text-accent-fg shadow-sm hover:not-disabled:bg-accent-bg-hover"
            }
            Self::Secondary => {
                "border-border bg-panel text-text shadow-sm hover:not-disabled:bg-hover"
            }
            // Its surface hardly stands out from a panel, so the theme with high contrast adds an edge.
            Self::Danger => {
                "border-transparent bg-failure-bg text-failure-fg in-data-[theme=high-contrast]:border-failure-fg hover:not-disabled:bg-failure-bg-hover"
            }
            Self::Ghost => "border-transparent text-text hover:not-disabled:bg-hover",
        }
    }

    /// The classes of a button of this variant, without its width. It is higher on touch screens.
    pub(super) fn classes(self) -> String {
        format!(
            "inline-flex h-9 pointer-coarse:h-10 shrink-0 items-center justify-center gap-2 rounded-md border font-medium transition-press active:not-disabled:translate-y-px disabled:cursor-not-allowed disabled:opacity-50 {}",
            self.class()
        )
    }
}

/// A native `<button>`, which mouse, keyboard and screen readers can use. Events such as
/// `on:click` go to the `<button>` itself.
#[component]
pub fn Button(
    #[prop(optional)] variant: ButtonVariant,
    /// Whether it submits its form. Otherwise it does nothing without an event handler.
    #[prop(optional)]
    submit: bool,
    /// A disabled button cannot be focused or clicked.
    #[prop(optional)]
    disabled: bool,
    /// Whether its action is running: it shows a spinner before the text and is disabled, so that
    /// nobody starts the action twice.
    #[prop(optional)]
    loading: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            r#type=if submit { "submit" } else { "button" }
            disabled=disabled || loading
            aria-busy=loading.then_some("true")
            class=format!("px-4 {}", variant.classes())
        >
            {loading.then(|| view! { <SpinningIcon/> })}
            {children()}
        </button>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn a_button_submits_its_form_only_if_asked_to() {
        let plain = html(|| view! { <Button>"Cancel"</Button> });
        let submit = html(|| view! { <Button submit=true>"Save"</Button> });

        assert!(plain.contains(r#"type="button""#), "{plain}");
        assert!(submit.contains(r#"type="submit""#), "{submit}");
    }

    #[test]
    fn a_disabled_button_is_a_disabled_element() {
        // The attributes before the classes, which mention `disabled:` themselves.
        let attributes = |html: String| html.split(" class=").next().unwrap_or_default().to_owned();
        let enabled = attributes(html(|| view! { <Button>"Merge"</Button> }));
        let disabled = attributes(html(|| view! { <Button disabled=true>"Merge"</Button> }));

        assert_eq!(enabled, r#"<button type="button""#);
        assert_eq!(disabled, r#"<button type="button" disabled"#);
    }

    #[test]
    fn a_loading_button_cannot_be_used_twice_and_says_that_it_is_busy() {
        let html =
            html(|| view! { <Button submit=true loading=true>"Creating the project"</Button> });

        assert!(
            html.starts_with(r#"<button type="submit" disabled aria-busy="true""#),
            "{html}"
        );
        // The spinner comes before the text, which screen readers read instead of it.
        let spinner = html.find("<svg").unwrap_or(usize::MAX);
        let text = html.find("Creating the project").unwrap_or_default();
        assert!(spinner < text, "{html}");
        assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    }

    #[test]
    fn a_button_that_is_not_loading_is_not_busy() {
        let html = html(|| view! { <Button>"Merge"</Button> });

        assert!(!html.contains("aria-busy"), "{html}");
        assert!(!html.contains("<svg"), "{html}");
    }
}
