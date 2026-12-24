use leptos::prelude::*;

use super::{CONTROL, Description, FIELD, LABEL, LINE};
use crate::components::icon::{Icon, IconName};

/// One choice of a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    /// What the form sends.
    value: String,
    /// What the user sees.
    label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// A native `<select>` with its label, for one of a few known choices. Chrome and Safari also show the
/// open list in our design; Firefox shows its own list, because it cannot style it yet.
#[component]
pub fn Select(
    /// Unique on the page.
    #[prop(into)]
    id: String,
    /// The name under which the form sends the value.
    #[prop(into)]
    name: String,
    #[prop(into)] label: String,
    /// The choices in their order. Without a `value`, the browser selects the first.
    options: Vec<SelectOption>,
    /// The value of the selected option, such as that of a rejected submission.
    #[prop(optional, into)]
    value: Option<String>,
    /// What to choose and why, shown below the field.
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
        "select-list truncate pr-9 pl-3 {LINE} {CONTROL} {}",
        description.border()
    );
    let options = options
        .into_iter()
        .map(|option| {
            let selected = value.as_deref() == Some(option.value.as_str());
            view! {
                <option value=option.value selected=selected>
                    {option.label}
                </option>
            }
        })
        .collect_view();
    view! {
        <div class=FIELD>
            <label for=id.clone() class=LABEL>
                {label}
            </label>
            <div class="relative">
                <select
                    id=id
                    name=name
                    disabled=disabled
                    aria-describedby=description.ids()
                    aria-invalid=description.invalid()
                    class=class
                >
                    // Only this button can end a long choice in an ellipsis in Chrome. It is part of
                    // the select, not a control of its own, which browsers know and `inert` tells
                    // the others, such as axe. Firefox does not show it.
                    <button inert inner_html=SELECTED></button>
                    {options}
                </select>
                // Clicks go through the icon to the field.
                <span class="pointer-events-none absolute inset-y-0 right-3 flex items-center text-text-muted">
                    <Icon name=IconName::ChevronDown/>
                </span>
            </div>
            {description.view()}
        </div>
    }
}

/// Where browsers that show our list put the selected choice. `view!` does not know the element, and
/// takes a literal for `inner_html` as an attribute, so it is a constant.
const SELECTED: &str = "<selectedcontent></selectedcontent>";

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    fn roles() -> Vec<SelectOption> {
        vec![
            SelectOption::new("reader", "Reader"),
            SelectOption::new("developer", "Developer"),
            SelectOption::new("maintainer", "Maintainer"),
        ]
    }

    #[test]
    fn the_label_help_and_error_belong_to_the_field() {
        let html = html(|| {
            view! {
                <Select
                    id="role"
                    name="role"
                    label="Role"
                    options=roles()
                    help="Decides what the member may do."
                    error="Choose a role."
                />
            }
        });

        assert!(html.contains(r#"<label for="role""#), "{html}");
        assert!(html.contains(r#"<select id="role""#), "{html}");
        assert!(
            html.contains(r#"aria-describedby="role-help role-error""#),
            "{html}"
        );
        assert!(html.contains(r#"id="role-help""#), "{html}");
        assert!(html.contains(r#"id="role-error""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#), "{html}");
    }

    #[test]
    fn the_option_with_the_value_is_selected() {
        let html = html(|| {
            view! { <Select id="role" name="role" label="Role" options=roles() value="developer"/> }
        });

        assert!(html.contains(r#"<select id="role" name="role""#), "{html}");
        assert!(
            html.contains(r#"<option value="reader">Reader</option>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<option value="developer" selected>Developer</option>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<option value="maintainer">Maintainer</option>"#),
            "{html}"
        );
    }

    #[test]
    fn without_a_value_no_option_is_selected() {
        let html = html(|| view! { <Select id="role" name="role" label="Role" options=roles()/> });

        assert!(!html.contains(" selected>"), "{html}");
    }

    #[test]
    fn a_disabled_field_is_a_disabled_element() {
        let html = html(|| {
            view! { <Select id="role" name="role" label="Role" options=roles() disabled=true/> }
        });

        assert!(
            html.contains(r#"<select id="role" name="role" disabled"#),
            "{html}"
        );
    }
}
