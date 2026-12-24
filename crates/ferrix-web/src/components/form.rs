//! Form fields: native elements that work in an ordinary form without JavaScript. Each has a label,
//! and optionally a help text and an error text, which screen readers announce with the field. The
//! caller gives each field an `id` that is unique on the page; the texts get ids derived from it.

mod checkbox;
mod copy_field;
mod select;
mod switch;
mod text_area;
mod text_field;

pub use checkbox::Checkbox;
pub use copy_field::{CopyField, CopyFieldTexts};
pub use select::{Select, SelectOption};
pub use switch::Switch;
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
            "border-border-strong hover:not-disabled:border-text-muted"
        }
    }

    /// The border of a checkbox or switch, which takes the colour of its surface when checked, but
    /// never hides an error.
    fn toggle_border(&self) -> &'static str {
        if self.error.is_some() {
            "border-failure-fg"
        } else {
            "border-border-strong checked:border-accent-bg hover:not-disabled:not-checked:border-text-muted"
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

/// The classes of a text field, text area and select, after those of its border and padding. The text
/// is larger on touch screens, because iOS zooms into the page when a field with less than 16px gets
/// the focus.
const CONTROL: &str = "w-full rounded-md border bg-panel text-text shadow-sm transition pointer-coarse:text-lg disabled:cursor-not-allowed disabled:opacity-50";
/// The height of a field with a single line, the same as that of a button.
const LINE: &str = "h-9 pointer-coarse:h-10";
/// The classes of the label above a field.
const LABEL: &str = "font-medium";
/// The classes around a label, its field and their texts.
const FIELD: &str = "flex w-full max-w-sm flex-col gap-1.5";
/// The classes of a checkbox and a switch, after those of their shape and border. On touch
/// screens an invisible area of at least 40px around the control takes taps, too.
const TOGGLE: &str = "relative shrink-0 appearance-none border bg-panel transition checked:bg-accent-bg disabled:cursor-not-allowed disabled:opacity-50 pointer-coarse:after:absolute pointer-coarse:after:-inset-3";

/// A checkbox or switch with its label and texts to the right.
fn toggle(
    id: String,
    label: String,
    description: Description,
    input: impl IntoView,
) -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-start gap-2.5">
            {input}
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
