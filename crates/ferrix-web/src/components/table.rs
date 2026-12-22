use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;

/// The cells: 8px × 16px, on one line, so that a row is about 40px high. A table wider than its
/// space scrolls sideways inside its frame instead.
const TABLE_CLASS: &str = "w-full border-collapse text-left \
    [&_:is(th,td)]:px-4 [&_:is(th,td)]:py-2 [&_:is(th,td)]:whitespace-nowrap \
    [&_th]:text-sm [&_th]:font-semibold [&_th]:text-text-muted [&_tbody_tr:hover]:bg-panel-subtle \
    [&_tr]:border-b [&_tr]:border-border [&_tbody_tr:last-child]:border-b-0";

/// A `<table>` in a frame that scrolls sideways when the table is wider than the screen, while the
/// page itself does not. The caller gives the rows, such as `<thead>` and `<tbody>`, with `<th>`
/// and `<td>` cells.
///
/// The frame can be focused, so that the keyboard can scroll it with the arrow keys, and screen
/// readers announce it under `label`, such as "Pipelines". It is a stop for Tab even when the
/// table fits, because knowing whether it overflows would need an island.
///
/// `label` is the hidden caption of the table, which also names the frame, so that both have the
/// same name. Its id is counted up on the server, so the component is not for islands, where the
/// browser would count differently.
#[component]
pub fn Table(#[prop(into)] label: String, children: Children) -> impl IntoView {
    let caption = format!(
        "table-caption-{}",
        NEXT_CAPTION.fetch_add(1, Ordering::Relaxed)
    );
    let labelled_by = caption.clone();
    view! {
        <div
            role="region"
            aria-labelledby=labelled_by
            tabindex="0"
            class="w-full max-w-full overflow-x-auto rounded-lg border border-border bg-panel"
        >
            <table class=TABLE_CLASS>
                <caption id=caption class="sr-only">
                    {label}
                </caption>
                {children()}
            </table>
        </div>
    }
}

/// The number in the id of the next caption. It wraps around instead of overflowing, long after
/// any page could contain two tables with the same number.
static NEXT_CAPTION: AtomicU64 = AtomicU64::new(0);

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    /// The value of the first `attribute="…"` in `html`.
    fn attribute<'a>(html: &'a str, attribute: &str) -> &'a str {
        let start = format!(r#"{attribute}=""#);
        html.split(start.as_str())
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or_default()
    }

    #[test]
    fn a_table_is_a_region_that_the_keyboard_can_reach_named_by_its_caption() {
        let table = html(|| {
            view! {
                <Table label="Pipelines">
                    <tbody><tr><td>"main"</td></tr></tbody>
                </Table>
            }
        });

        let region = table.split('>').next().unwrap_or_default();
        assert!(region.starts_with("<div"), "{table}");
        assert!(region.contains(r#"role="region""#), "{table}");
        assert!(region.contains(r#"tabindex="0""#), "{table}");
        let caption = table.split("<caption").nth(1).unwrap_or_default();
        let id = attribute(caption, "id");
        assert!(!id.is_empty(), "{table}");
        assert_eq!(attribute(region, "aria-labelledby"), id, "{table}");
        assert!(caption.contains(">Pipelines</caption>"), "{table}");
        assert!(table.contains("<td>main</td>"), "{table}");
    }

    #[test]
    fn two_tables_have_captions_with_different_ids() {
        let first = html(|| view! { <Table label="Pipelines">""</Table> });
        let second = html(|| view! { <Table label="Pipelines">""</Table> });

        assert_ne!(
            attribute(&first, "aria-labelledby"),
            attribute(&second, "aria-labelledby")
        );
    }
}
