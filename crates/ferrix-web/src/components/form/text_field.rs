use leptos::prelude::*;

use super::{CONTROL, Description, FIELD, LABEL, LINE};

/// What a [`TextField`] takes, which decides the keyboard on phones and what browsers check.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFieldKind {
    #[default]
    Text,
    Email,
    /// Shows dots instead of the text.
    Password,
}

impl TextFieldKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Password => "password",
        }
    }
}

/// A single-line native `<input>` with its label.
#[component]
pub fn TextField(
    /// Unique on the page.
    #[prop(into)]
    id: String,
    /// The name under which the form sends the value.
    #[prop(into)]
    name: String,
    #[prop(into)] label: String,
    #[prop(optional)] kind: TextFieldKind,
    /// What the field shows when the page loads, such as the value of a rejected submission. Never
    /// set it for a password, which would put the password into the page.
    #[prop(optional, into)]
    value: Option<String>,
    /// What to enter and why, shown below the field.
    #[prop(optional, into)]
    help: Option<String>,
    /// What is wrong with the value and how to correct it.
    #[prop(optional, into)]
    error: Option<String>,
    /// The kind of value for the browser to fill in, such as `email` or `current-password`.
    #[prop(optional)]
    autocomplete: Option<&'static str>,
    /// A disabled field cannot be focused or changed, and the form does not send it.
    #[prop(optional)]
    disabled: bool,
) -> impl IntoView {
    let description = Description::new(&id, help, error);
    let class = format!("px-3 {LINE} {CONTROL} {}", description.border());
    view! {
        <div class=FIELD>
            <label for=id.clone() class=LABEL>
                {label}
            </label>
            <input
                id=id
                r#type=kind.as_str()
                name=name
                value=value
                autocomplete=autocomplete
                disabled=disabled
                aria-describedby=description.ids()
                aria-invalid=description.invalid()
                class=class
            />
            {description.view()}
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
                <TextField
                    id="email"
                    name="email"
                    label="Email"
                    help="We never show it."
                    error="Enter an email address."
                />
            }
        });

        assert!(html.contains(r#"<label for="email""#), "{html}");
        assert!(html.contains(r#"<input id="email""#), "{html}");
        assert!(
            html.contains(r#"aria-describedby="email-help email-error""#),
            "{html}"
        );
        assert!(html.contains(r#"id="email-help""#), "{html}");
        assert!(html.contains(r#"id="email-error""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#), "{html}");
    }

    #[test]
    fn a_field_without_texts_describes_nothing_and_is_valid() {
        let html = html(|| view! { <TextField id="name" name="name" label="Name"/> });

        assert!(!html.contains("aria-describedby"), "{html}");
        assert!(!html.contains("aria-invalid"), "{html}");
        assert!(!html.contains("<p"), "{html}");
    }

    #[test]
    fn the_form_sends_the_value_under_the_name() {
        let html = html(|| {
            view! {
                <TextField
                    id="invite-email"
                    name="email"
                    label="Email"
                    kind=TextFieldKind::Email
                    value="ada@example.com"
                    autocomplete="email"
                />
            }
        });

        assert!(
            html.contains(
                r#"<input id="invite-email" type="email" name="email" value="ada@example.com" autocomplete="email""#
            ),
            "{html}"
        );
    }

    #[test]
    fn a_password_field_hides_the_text() {
        let html = html(|| {
            view! {
                <TextField
                    id="sign-in-password"
                    name="password"
                    label="Password"
                    kind=TextFieldKind::Password
                    autocomplete="current-password"
                />
            }
        });

        assert!(
            html.contains(
                r#"<input id="sign-in-password" type="password" name="password" autocomplete="current-password""#
            ),
            "{html}"
        );
    }

    #[test]
    fn a_disabled_field_is_a_disabled_element() {
        let html = html(|| view! { <TextField id="name" name="name" label="Name" disabled=true/> });

        assert!(
            html.contains(r#"<input id="name" type="text" name="name" disabled"#),
            "{html}"
        );
    }

    #[test]
    fn a_value_cannot_end_the_attribute() {
        let html = html(
            || view! { <TextField id="name" name="name" label="Name" value=r#""><script>"#/> },
        );

        assert!(
            html.contains(r#"value="&quot;&gt;&lt;script&gt;""#),
            "{html}"
        );
    }
}
