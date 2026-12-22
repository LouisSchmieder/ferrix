use leptos::prelude::*;

/// How prominent a [`Button`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action of a page or dialog; at most one per view.
    Primary,
    /// Every other action.
    #[default]
    Secondary,
    /// An action that deletes or cannot be undone.
    Danger,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => {
                "border-accent-bg bg-accent-bg text-accent-fg hover:not-disabled:opacity-90"
            }
            Self::Secondary => {
                "border-border-strong bg-panel text-text hover:not-disabled:bg-hover"
            }
            Self::Danger => {
                "border-failure-fg bg-panel text-failure-fg hover:not-disabled:bg-failure-bg"
            }
        }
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
    children: Children,
) -> impl IntoView {
    view! {
        <button
            r#type=if submit { "submit" } else { "button" }
            disabled=disabled
            class=format!(
                "inline-flex h-9 items-center gap-2 rounded-md border px-4 font-medium disabled:cursor-not-allowed disabled:opacity-50 {}",
                variant.class(),
            )
        >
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
}
