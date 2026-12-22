use leptos::prelude::*;

use super::{Description, LABEL};

/// A native checkbox with its label to the right, for a choice between yes and no.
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
    view! {
        <div class="flex w-full max-w-sm items-start gap-2">
            <input
                id=id.clone()
                r#type="checkbox"
                name=name
                value=value
                checked=checked
                disabled=disabled
                aria-describedby=description.ids()
                aria-invalid=description.invalid()
                class="mt-0.5 size-4 shrink-0 accent-accent disabled:cursor-not-allowed disabled:opacity-50"
            />
            <div class="flex flex-col gap-1">
                <label for=id class=LABEL>
                    {label}
                </label>
                {description.view()}
            </div>
        </div>
    }
}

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
