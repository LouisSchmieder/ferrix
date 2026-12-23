use leptos::prelude::*;

/// Tabs that switch between pages of their own: each [`Tab`] is a link, so they work with ordinary
/// page loads, and the keyboard moves between them with Tab like between other links.
#[component]
pub fn Tabs(
    /// What screen readers announce for the whole navigation, such as the name of the merge request.
    #[prop(into)]
    label: String,
    tab: Vec<Tab>,
) -> impl IntoView {
    let tabs = tab
        .into_iter()
        .map(|Tab { href, current, children }| {
            // The line under the current tab covers the line under all of them.
            let class = if current {
                "border-accent font-medium text-text"
            } else {
                "border-transparent text-text-muted hover:border-border-strong hover:text-text"
            };
            view! {
                <li class="-mb-px flex">
                    <a
                        href=href
                        aria-current=current.then_some("page")
                        class=format!(
                            "inline-flex h-9 items-center gap-2 border-b-2 px-3 no-underline focus-visible:-outline-offset-2 {class}",
                        )
                    >
                        {children()}
                    </a>
                </li>
            }
        })
        .collect_view();
    view! {
        // Scrolls sideways when the tabs are wider than the screen, instead of the whole page, and
        // fades out at each edge beyond which tabs are hidden. The list is as wide as the tabs, so
        // that its line runs under all of them. A scrolling element clips what lies outside, so the
        // focus ring of a tab lies inside it. The script inside the bar is not displayed, so the
        // component stays one element wherever it is placed.
        <nav aria-label=label class="scroll-fade overflow-x-auto">
            <ul class="flex w-max min-w-full gap-1 border-b border-border">{tabs}</ul>
            <script inner_html=SCROLL_TO_CURRENT></script>
        </nav>
    }
}

/// Runs as soon as the bar is parsed, usually before the first paint, and scrolls the bar so that the
/// current tab is fully visible, if it is not already: centred, so that it lies clear of the faded
/// edges, or at the end of the bar if it is the last tab. It moves only the bar, never the page, which
/// `scrollIntoView` would. The same text on every page, so that a later Content Security Policy can
/// allow it by its hash. The 24px are the width of the faded edges, which `scroll-fade` in
/// `style/main.css` defines.
const SCROLL_TO_CURRENT: &str = "(function(){var bar=document.currentScript.parentElement,tab=bar.querySelector('[aria-current=\"page\"]');if(!tab)return;var frame=bar.getBoundingClientRect(),box=tab.getBoundingClientRect();if(box.left<frame.left+24||box.right>frame.right-24)bar.scrollLeft+=box.left+box.width/2-frame.left-frame.width/2})();";

/// One entry of [`Tabs`], a native `<a>`: `<Tab slot href="…">"Changes"</Tab>`.
#[slot]
pub struct Tab {
    #[prop(into)]
    href: String,
    /// Whether it leads to the page that shows it. Exactly one tab should be current.
    #[prop(optional)]
    current: bool,
    children: Children,
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn tabs_are_links_in_a_navigation_with_its_label() {
        let html = html(|| {
            view! {
                <Tabs label="Merge request">
                    <Tab slot href="/overview">"Overview"</Tab>
                </Tabs>
            }
        });

        assert!(
            html.starts_with(r#"<nav aria-label="Merge request""#),
            "{html}"
        );
        assert!(html.contains(r#"<a href="/overview""#), "{html}");
        assert!(html.contains("Overview"), "{html}");
    }

    #[test]
    fn only_the_tab_of_the_current_page_is_marked_as_current() {
        let html = html(|| {
            view! {
                <Tabs label="Merge request">
                    <Tab slot href="/overview" current=true>"Overview"</Tab>
                    <Tab slot href="/changes">"Changes"</Tab>
                </Tabs>
            }
        });

        assert!(
            html.contains(r#"<a href="/overview" aria-current="page""#),
            "{html}"
        );
        assert_eq!(html.matches(" aria-current=").count(), 1, "{html}");
    }
}
