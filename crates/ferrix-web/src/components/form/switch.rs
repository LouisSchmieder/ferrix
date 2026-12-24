use leptos::prelude::*;

use super::{Description, TOGGLE, toggle};

/// A switch with its label to the right, for turning something on and off. It is a native checkbox
/// that screen readers announce as a switch, so it takes effect when its form is sent, not at once.
/// Both its values are valid, so it has no error text.
#[component]
pub fn Switch(
    /// Unique on the page.
    #[prop(into)]
    id: String,
    /// The name under which the form sends the value, but only if the switch is on.
    #[prop(into)]
    name: String,
    /// What is on or off. It stays the same in both states.
    #[prop(into)]
    label: String,
    /// What the form sends; without one, browsers send `on`.
    #[prop(optional, into)]
    value: Option<String>,
    /// Whether the switch is on when the page loads.
    #[prop(optional)]
    checked: bool,
    /// What turning it on does, shown below the label.
    #[prop(optional, into)]
    help: Option<String>,
    /// A disabled switch cannot be focused or changed, and the form does not send it.
    #[prop(optional)]
    disabled: bool,
) -> impl IntoView {
    let description = Description::new(&id, help, None);
    let class = format!(
        "flex h-5 w-9 items-center rounded-full p-0.5 duration-slow {TOGGLE} {} {THUMB}",
        description.toggle_border()
    );
    let input = view! {
        <input
            id=id.clone()
            r#type="checkbox"
            role="switch"
            name=name
            value=value
            checked=checked
            disabled=disabled
            aria-describedby=description.ids()
            class=class
        />
    };
    toggle(id, label, description, input)
}

/// The part that moves. Its edge is only visible with forced colours, which drop its background.
const THUMB: &str = "before:size-3.5 before:rounded-full before:border before:border-transparent before:bg-text-muted before:transition before:duration-slow checked:before:translate-x-4 checked:before:bg-accent-fg";

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn it_is_a_checkbox_that_screen_readers_announce_as_a_switch() {
        let html = html(|| {
            view! {
                <Switch
                    id="squash"
                    name="squash"
                    label="Squash commits"
                    help="Applies to new merge requests."
                    value="yes"
                    checked=true
                />
            }
        });

        assert!(
            html.contains(
                r#"<input id="squash" type="checkbox" role="switch" name="squash" value="yes" checked aria-describedby="squash-help""#
            ),
            "{html}"
        );
        assert!(html.contains(r#"<label for="squash""#), "{html}");
        assert!(html.contains(r#"id="squash-help""#), "{html}");
    }

    #[test]
    fn a_disabled_switch_that_is_off_is_a_disabled_element_and_not_checked() {
        let html = html(|| {
            view! { <Switch id="squash" name="squash" label="Squash commits" disabled=true/> }
        });

        assert!(
            html.contains(
                r#"<input id="squash" type="checkbox" role="switch" name="squash" disabled class="#
            ),
            "{html}"
        );
    }
}
