use leptos::prelude::*;

use super::{Description, TOGGLE, toggle};

/// A native checkbox with its label to the right, for a choice between yes and no, such as agreeing
/// to something. For turning something on and off, use a [`Switch`](super::Switch).
#[component]
pub fn Checkbox(
    /// Unique on the page.
    #[prop(into)]
    id: String,
    /// The name under which the form sends the value, but only if the box is checked.
    #[prop(into)]
    name: String,
    #[prop(into)] label: String,
    /// What the form sends; without one, browsers send `on`.
    #[prop(optional, into)]
    value: Option<String>,
    /// Whether the box is checked when the page loads.
    #[prop(optional)]
    checked: bool,
    /// What the choice means, shown below the field.
    #[prop(optional, into)]
    help: Option<String>,
    /// What is wrong with the choice and how to correct it.
    #[prop(optional, into)]
    error: Option<String>,
    /// A disabled field cannot be focused or changed, and the form does not send it.
    #[prop(optional)]
    disabled: bool,
) -> impl IntoView {
    let description = Description::new(&id, help, error);
    let class = format!(
        "mt-px grid size-4.5 place-items-center rounded-[5px] {TOGGLE} {} {CHECK_MARK}",
        description.toggle_border()
    );
    let input = view! {
        <input
            id=id.clone()
            r#type="checkbox"
            name=name
            value=value
            checked=checked
            disabled=disabled
            aria-describedby=description.ids()
            aria-invalid=description.invalid()
            class=class
        />
    };
    toggle(id, label, description, input)
}

/// The check mark: two edges of a box, turned. Being edges, it also shows with forced colours.
const CHECK_MARK: &str = "before:-mt-0.5 before:h-1.5 before:w-2.5 before:scale-0 before:-rotate-45 before:border-b-2 before:border-l-2 before:border-accent-fg before:transition checked:before:scale-100";

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn the_label_help_and_error_belong_to_the_field() {
        let html = html(|| {
            view! {
                <Checkbox
                    id="terms"
                    name="terms"
                    label="I accept the terms"
                    help="You can read them at any time."
                    error="Accept the terms to continue."
                />
            }
        });

        assert!(
            html.contains(r#"<input id="terms" type="checkbox""#),
            "{html}"
        );
        assert!(html.contains(r#"<label for="terms""#), "{html}");
        assert!(
            html.contains(r#"aria-describedby="terms-help terms-error""#),
            "{html}"
        );
        assert!(html.contains(r#"id="terms-help""#), "{html}");
        assert!(html.contains(r#"id="terms-error""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#), "{html}");
    }

    #[test]
    fn the_form_sends_the_value_only_if_checked() {
        let checked = html(|| {
            view! { <Checkbox id="notify" name="notify" label="Notify me" value="yes" checked=true/> }
        });
        let unchecked = html(|| {
            view! { <Checkbox id="notify" name="notify" label="Notify me" value="yes"/> }
        });

        assert!(
            checked.contains(
                r#"<input id="notify" type="checkbox" name="notify" value="yes" checked"#
            ),
            "{checked}"
        );
        assert!(
            unchecked
                .contains(r#"<input id="notify" type="checkbox" name="notify" value="yes" class="#),
            "{unchecked}"
        );
    }

    #[test]
    fn a_disabled_field_is_a_disabled_element() {
        let html = html(|| {
            view! { <Checkbox id="notify" name="notify" label="Notify me" disabled=true/> }
        });

        assert!(
            html.contains(r#"<input id="notify" type="checkbox" name="notify" disabled"#),
            "{html}"
        );
    }
}
