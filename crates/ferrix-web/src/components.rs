//! The reusable components of pages and islands. Each one needs an example in the design book, and
//! a test in `ferrix-design-book` fails without one. Pages and one-off parts do not belong here.
//!
//! Components contain no texts of their own: they get them as arguments, already translated.

mod badge;
mod button;
mod form;
mod icon;
mod link;

pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonVariant};
pub use form::{Checkbox, Select, SelectOption, TextArea, TextField, TextFieldKind};
pub use icon::{Icon, IconName};
pub use link::{Link, LinkVariant};

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use leptos::prelude::*;

    /// The HTML that the server sends for the view.
    pub(super) fn html<V: RenderHtml>(view: impl FnOnce() -> V) -> String {
        Owner::new().with(|| view().to_html())
    }
}
