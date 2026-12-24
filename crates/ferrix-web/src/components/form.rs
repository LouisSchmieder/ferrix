//! Form fields: native elements that work in an ordinary form without JavaScript. Each has a label,
//! and optionally a help text and an error text, which screen readers announce with the field. The
//! caller gives each field an `id` that is unique on the page; the texts get ids derived from it.

mod checkbox;
mod select;
mod text_area;
mod text_field;

pub use checkbox::Checkbox;
pub use select::{Select, SelectOption};
pub use text_area::TextArea;
pub use text_field::{TextField, TextFieldKind, TextFieldProps};

use leptos::prelude::*;

use super::icon::{Icon, IconName};

/// The help and error texts of a field, which the field refers to with `aria-describedby`.
struct Description {
    help: Option<(String, String)>,
    error: Option<(String, String)>,
}

impl Description {
    fn new(id: &str, help: Option<String>, error: Option<String>) -> Self {
        Self {
            help: help.map(|text| (format!("{id}-help"), text)),
            error: error.map(|text| (format!("{id}-error"), text)),
        }
    }

    /// The value of `aria-describedby`: the ids of the texts, the help first.
    fn ids(&self) -> Option<String> {
        let ids: Vec<&str> = [&self.help, &self.error]
            .into_iter()
            .flatten()
            .map(|(id, _)| id.as_str())
            .collect();
        (!ids.is_empty()).then(|| ids.join(" "))
    }

    /// The value of `aria-invalid`, which is missing for a field without an error.
    fn invalid(&self) -> Option<&'static str> {
        self.error.is_some().then_some("true")
    }

    /// The border of the control, in the colour of errors if there is one.
    fn border(&self) -> &'static str {
        if self.error.is_some() {
            "border-failure-fg"
        } else {
            "border-border-strong"
        }
    }

    /// The texts themselves. An error appears with an icon, as every status colour does.
    fn view(self) -> impl IntoView {
        let help = self.help.map(|(id, text)| {
            view! {
                <p id=id class="text-sm text-text-muted">
                    {text}
                </p>
            }
        });
        let error = self.error.map(|(id, text)| {
            view! {
                <p id=id class="flex items-center gap-1 text-sm font-medium text-failure-fg">
                    <Icon name=IconName::Cross/>
                    {text}
                </p>
            }
        });
        (help, error)
    }
}

/// The classes of a text field, text area and select, after those of its border.
const CONTROL: &str = "w-full rounded-md border bg-panel px-3 text-text disabled:cursor-not-allowed disabled:opacity-50";
/// The classes of the label above a field.
const LABEL: &str = "font-medium";
/// The classes around a label, its field and their texts.
const FIELD: &str = "flex w-full max-w-sm flex-col gap-1";

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn an_error_shows_in_the_border_and_with_an_icon() {
        let icon = html(|| view! { <Icon name=IconName::Cross/> });
        let with_error = html(|| {
            view! { <TextField id="name" name="name" label="Name" error="Enter a name."/> }
        });
        let without = html(|| view! { <TextField id="name" name="name" label="Name"/> });

        assert!(with_error.contains("border-failure-fg"), "{with_error}");
        assert!(with_error.contains(&icon), "{with_error}");
        assert!(!without.contains("border-failure-fg"), "{without}");
        assert!(!without.contains("<svg"), "{without}");
    }
}
