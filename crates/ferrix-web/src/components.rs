//! The reusable components of pages and islands. Each one needs an example in the design book, and
//! a test in `ferrix-design-book` fails without one. Pages and one-off parts do not belong here.
//!
//! Components contain no texts of their own: they get them as arguments, already translated.

mod badge;
mod button;
mod card;
mod confirm_dialog;
mod dropdown_menu;
mod empty_state;
mod form;
mod icon;
mod icon_button;
mod link;
mod notice;
mod spinner;
mod table;
mod tabs;

pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonVariant};
pub use card::{Card, CardFooter};
pub use confirm_dialog::ConfirmDialog;
pub use dropdown_menu::{DropdownMenu, MenuLink};
pub use empty_state::EmptyState;
pub use form::{
    Checkbox, CopyField, CopyFieldTexts, Select, SelectOption, Switch, TextArea, TextField,
    TextFieldKind, TextFieldProps,
};
pub use icon::{Icon, IconName};
pub use icon_button::IconButton;
pub use link::{Link, LinkVariant};
pub use notice::{Notice, NoticeVariant};
pub use spinner::Spinner;
pub use table::Table;
pub use tabs::{Tab, Tabs};

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use leptos::prelude::*;

    /// The HTML that the server sends for the view.
    pub(super) fn html<V: RenderHtml>(view: impl FnOnce() -> V) -> String {
        Owner::new().with(|| view().to_html())
    }
}
