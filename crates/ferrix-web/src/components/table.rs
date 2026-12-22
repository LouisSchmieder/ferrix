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
/// `label` names both the frame and the table, the latter through a hidden caption.
#[component]
pub fn Table(#[prop(into)] label: String, children: Children) -> impl IntoView {
    let caption = label.clone();
    view! {
        <div
            role="region"
            aria-label=label
            tabindex="0"
            class="w-full max-w-full overflow-x-auto rounded-lg border border-border bg-panel"
        >
            <table class=TABLE_CLASS>
                <caption class="sr-only">{caption}</caption>
                {children()}
            </table>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn a_table_is_a_named_region_that_the_keyboard_can_reach_with_a_caption_of_the_same_name() {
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
        assert!(region.contains(r#"aria-label="Pipelines""#), "{table}");
        assert!(region.contains(r#"tabindex="0""#), "{table}");
        assert!(
            table.contains(r#"<caption class="sr-only">Pipelines</caption>"#),
            "{table}"
        );
        assert!(table.contains("<td>main</td>"), "{table}");
    }
}
