use leptos::prelude::*;

use super::{CONTROL, Description, FIELD, LABEL};

/// A native `<textarea>` with its label, for text over several lines. It grows with its text up to a
/// limit and scrolls beyond it.
#[component]
pub fn TextArea(
    /// Unique on the page.
    #[prop(into)]
    id: String,
    /// The name under which the form sends the value.
    #[prop(into)]
    name: String,
    #[prop(into)] label: String,
    /// What the field shows when the page loads, such as the value of a rejected submission.
    #[prop(optional, into)]
    value: Option<String>,
    /// What to enter and why, shown below the field.
    #[prop(optional, into)]
    help: Option<String>,
    /// What is wrong with the value and how to correct it.
    #[prop(optional, into)]
    error: Option<String>,
    /// A disabled field cannot be focused or changed, and the form does not send it.
    #[prop(optional)]
    disabled: bool,
) -> impl IntoView {
    let description = Description::new(&id, help, error);
    let class = format!(
        "field-sizing-content max-h-100 min-h-24 px-3 py-2 {CONTROL} {}",
        description.border()
    );
    view! {
        <div class=FIELD>
            <label for=id.clone() class=LABEL>
                {label}
            </label>
            <textarea
                id=id
                name=name
                disabled=disabled
                aria-describedby=description.ids()
                aria-invalid=description.invalid()
                class=class
            >
                {value.map(|value| text(&value))}
            </textarea>
            {description.view()}
        </div>
    }
}

/// The value as the content of the `<textarea>`. Leptos does not escape the children of a
/// `<textarea>` in the HTML of the server, so a value with `</textarea>` would end the element and
/// could add a script. Fixed in tachys 0.3 (leptos-rs/leptos#4821); remove this escaping on
/// upgrade, or values are escaped twice. The browser drops a newline right after `<textarea>`, so the content starts
/// with one, and a value that starts with a newline keeps it. In the browser the value becomes a
/// text node, which needs no escaping.
#[cfg(feature = "ssr")]
fn text(value: &str) -> String {
    let escaped = value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!("\n{escaped}")
}

#[cfg(not(feature = "ssr"))]
fn text(value: &str) -> String {
    value.to_owned()
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn the_label_help_and_error_belong_to_the_field() {
        let html = html(|| {
            view! {
                <TextArea
                    id="description"
                    name="description"
                    label="Description"
                    help="Markdown works."
                    error="Shorten the description."
                />
            }
        });

        assert!(html.contains(r#"<label for="description""#), "{html}");
        assert!(html.contains(r#"<textarea id="description""#), "{html}");
        assert!(
            html.contains(r#"aria-describedby="description-help description-error""#),
            "{html}"
        );
        assert!(html.contains(r#"id="description-help""#), "{html}");
        assert!(html.contains(r#"id="description-error""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#), "{html}");
    }

    #[test]
    fn the_form_sends_the_value_under_the_name() {
        let html = html(|| {
            view! { <TextArea id="body" name="body" label="Comment" value="Looks <good>"/> }
        });

        assert!(
            html.contains(r#"<textarea id="body" name="body""#),
            "{html}"
        );
        assert!(html.contains(">\nLooks &lt;good&gt;</textarea>"), "{html}");
    }

    #[test]
    fn a_disabled_field_is_a_disabled_element() {
        let html =
            html(|| view! { <TextArea id="body" name="body" label="Comment" disabled=true/> });

        assert!(
            html.contains(r#"<textarea id="body" name="body" disabled"#),
            "{html}"
        );
    }

    #[test]
    fn a_value_cannot_end_the_element() {
        let html = html(|| {
            view! {
                <TextArea id="body" name="body" label="Comment" value="</textarea><script>alert(1)</script> &lt;"/>
            }
        });

        assert!(
            html.contains(
                ">\n&lt;/textarea&gt;&lt;script&gt;alert(1)&lt;/script&gt; &amp;lt;</textarea>"
            ),
            "{html}"
        );
    }
}
