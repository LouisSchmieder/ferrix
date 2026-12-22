//! The reusable components of pages and islands. Each one needs an example in the design book, and
//! a test in `ferrix-design-book` fails without one. Pages and one-off parts do not belong here.
//!
//! Components contain no texts of their own: they get them as arguments, already translated.

mod badge;
mod button;
mod confirm_dialog;
mod dropdown_menu;
mod form;
mod icon;
mod link;
mod tabs;

pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonVariant};
pub use confirm_dialog::ConfirmDialog;
pub use dropdown_menu::{DropdownMenu, MenuLink};
pub use form::{Checkbox, Select, SelectOption, TextArea, TextField, TextFieldKind};
pub use icon::{Icon, IconName};
pub use link::{Link, LinkVariant};
pub use tabs::{Tab, Tabs};

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use leptos::prelude::*;

    /// The HTML that the server sends for the view.
    pub(super) fn html<V: RenderHtml>(view: impl FnOnce() -> V) -> String {
        Owner::new().with(|| view().to_html())
    }
}
