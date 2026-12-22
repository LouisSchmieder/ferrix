use leptos::prelude::*;

use super::icon::{Icon, IconName};

/// A button that opens a list of [`MenuLink`]s. The popover of the browser opens and closes it,
/// also with Enter, Space and Escape, closes it on a click outside and returns the focus to the
/// button; Tab moves through the entries. It needs no WASM, and screen readers announce the
/// button as expanded or collapsed. Like any disclosure, it stays open when Tab leaves its last
/// entry, until Escape, a click outside or the button closes it.
#[component]
pub fn DropdownMenu(
    /// Unique on the page: the button finds the menu by it.
    #[prop(into)]
    id: String,
    /// The text of the button.
    #[prop(into)]
    label: String,
    menu_link: Vec<MenuLink>,
) -> impl IntoView {
    let links = menu_link
        .into_iter()
        .map(|MenuLink { href, children }| {
            view! {
                <li>
                    <a
                        href=href
                        class="flex h-9 items-center gap-2 rounded-sm px-3 whitespace-nowrap text-text no-underline hover:bg-hover"
                    >
                        {children()}
                    </a>
                </li>
            }
        })
        .collect_view();
    view! {
        <button
            r#type="button"
            popovertarget=id.clone()
            class="inline-flex h-9 items-center gap-2 rounded-md border border-border-strong bg-panel px-4 font-medium text-text hover:bg-hover"
        >
            {label}
            <Icon name=IconName::ChevronDown/>
        </button>
        // Below the button, which the popover makes its anchor; above it where there is no room below.
        <div
            id=id
            popover
            class="inset-auto m-0 mt-1 min-w-48 rounded-md border border-border bg-panel p-1 text-text shadow-sm [position-area:block-end_span-inline-end] [position-try-fallbacks:flip-block]"
        >
            <ul>{links}</ul>
        </div>
    }
}

/// An entry of a [`DropdownMenu`], a native `<a>`: `<MenuLink slot href="…">"Settings"</MenuLink>`.
#[slot]
pub struct MenuLink {
    #[prop(into)]
    href: String,
    children: Children,
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn the_button_opens_the_menu_as_a_popover_of_the_browser() {
        let html = html(|| {
            view! {
                <DropdownMenu id="project-actions" label="Actions">
                    <MenuLink slot href="/settings">"Settings"</MenuLink>
                </DropdownMenu>
            }
        });

        assert!(
            html.contains(r#"<button type="button" popovertarget="project-actions""#),
            "{html}"
        );
        assert!(html.contains(r#"id="project-actions" popover"#), "{html}");
        assert!(html.contains("Actions"), "{html}");
    }

    #[test]
    fn its_entries_are_links_in_a_list() {
        let html = html(|| {
            view! {
                <DropdownMenu id="project-actions" label="Actions">
                    <MenuLink slot href="/settings">"Settings"</MenuLink>
                    <MenuLink slot href="/members">"Members"</MenuLink>
                </DropdownMenu>
            }
        });

        assert_eq!(html.matches("<li").count(), 2, "{html}");
        assert!(html.contains(r#"<a href="/settings""#), "{html}");
        assert!(html.contains(r#"<a href="/members""#), "{html}");
    }
}
