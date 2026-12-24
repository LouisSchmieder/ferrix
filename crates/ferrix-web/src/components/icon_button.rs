use leptos::prelude::*;

use super::button::ButtonVariant;

/// A square button that shows only an icon, which is its child: a native `<button>`. Events such as
/// `on:click` go to the `<button>` itself. Use a [`Button`](super::Button) with a text where there
/// is room for one, because not everybody knows what an icon means.
#[component]
pub fn IconButton(
    /// What the button does. Screen readers read it, and the browser shows it to a pointer.
    #[prop(into)]
    label: String,
    #[prop(default = ButtonVariant::Ghost)] variant: ButtonVariant,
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
            aria-label=label.clone()
            title=label
            class=format!("w-9 pointer-coarse:w-10 {}", variant.classes())
        >
            {children()}
        </button>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;
    use crate::components::{Icon, IconName};

    #[test]
    fn the_label_names_the_button_and_is_shown_to_a_pointer() {
        let html = html(|| {
            view! {
                <IconButton label="Close">
                    <Icon name=IconName::Cross/>
                </IconButton>
            }
        });

        assert!(
            html.starts_with(r#"<button type="button" aria-label="Close" title="Close""#),
            "{html}"
        );
        assert!(html.contains("<svg"), "{html}");
    }

    #[test]
    fn it_can_submit_its_form_and_be_disabled() {
        let html = html(|| {
            view! {
                <IconButton label="Remove" submit=true disabled=true>
                    <Icon name=IconName::Cross/>
                </IconButton>
            }
        });

        assert!(
            html.starts_with(r#"<button type="submit" disabled"#),
            "{html}"
        );
    }
}
