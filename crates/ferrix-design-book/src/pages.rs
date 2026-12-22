//! The pages of the design book: the overview with every example, and one page per example.

use std::sync::Arc;

use ferrix_web::{AppearanceSwitcher, AppearanceSwitcherTexts, Locale, apply_script};
use hydration_context::SsrSharedContext;
use leptos::config::LeptosOptions;
use leptos::hydration::HydrationScripts;
use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;

use crate::examples::{Component, EXAMPLE_TO_ROOT, Example};
use crate::{ASSETS, OUTPUT_NAME, STYLESHEET};

const TITLE: &str = "Ferrix design book";

/// The overview, at the root of the website.
pub(crate) fn overview(components: &[Component]) -> String {
    render(|| {
        let contents = components
            .iter()
            .map(|component| {
                view! {
                    <li>
                        <a href=format!("#{}", component.slug)>{component.name}</a>
                    </li>
                }
            })
            .collect_view();
        let sections = components
            .iter()
            .map(|component| {
                let examples = component
                    .examples
                    .iter()
                    .map(|example| {
                        view! {
                            <div class="book-example">
                                <h3 class="book-example-title">
                                    <a href=component.address(example)>
                                        {example.title}
                                    </a>
                                </h3>
                                <div class="book-canvas">{(example.view)()}</div>
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <section id=component.slug>
                        <h2 class="book-heading">{component.name}</h2>
                        {examples}
                    </section>
                }
            })
            .collect_view();
        view! {
            <Frame root="." title=TITLE.to_owned()>
                <nav aria-label="Components" class="book-contents">
                    <ul>{contents}</ul>
                </nav>
                {sections}
            </Frame>
        }
    })
}

/// The page of a single example, at `<component>/<example>/`, so that it can be compared on its own.
pub(crate) fn example(component: &Component, example: &Example) -> String {
    let title = format!("{}: {} – {TITLE}", component.name, example.title);
    let back = format!("{EXAMPLE_TO_ROOT}/#{}", component.slug);
    let address = component.address(example);
    let (name, heading, show) = (component.name, example.title, example.view);
    render(move || {
        view! {
            <Frame root=EXAMPLE_TO_ROOT title>
                <p class="book-back">
                    <a href=back>{name}</a>
                </p>
                <h2 class="book-heading">{heading}</h2>
                <div class="book-canvas" data-example=address>
                    {show()}
                </div>
            </Frame>
        }
    })
}

/// Renders a whole page as the server of the product would, islands included.
fn render<V: RenderHtml>(page: impl FnOnce() -> V) -> String {
    let owner = Owner::new_root(Some(Arc::new(SsrSharedContext::new())));
    owner.with(|| page().to_html())
}

/// The document around every page. `root` leads from the page to the root of the website, so that
/// the website works below any path.
#[component]
fn Frame(root: &'static str, title: String, children: Children) -> impl IntoView {
    let options = LeptosOptions::builder()
        .output_name(OUTPUT_NAME)
        .site_pkg_dir(ASSETS)
        .build();
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{title}</title>
                // Before the stylesheets, so that the stored theme and mode apply from the first paint.
                <script inner_html=apply_script()></script>
                <link rel="stylesheet" href=format!("{root}/{ASSETS}/{OUTPUT_NAME}.css")/>
                <link rel="stylesheet" href=format!("{root}/{ASSETS}/{STYLESHEET}")/>
                <HydrationScripts options islands=true root=root/>
            </head>
            <body>
                <header class="book-header">
                    <a href=format!("{root}/") class="book-brand">
                        {TITLE}
                    </a>
                    <div class="book-switcher">
                        <AppearanceSwitcher texts=AppearanceSwitcherTexts::new(Locale::en)/>
                    </div>
                </header>
                <main class="book-main">{children()}</main>
            </body>
        </html>
    }
}
