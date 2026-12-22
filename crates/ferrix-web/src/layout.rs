//! The frame of every page: document head, header and breadcrumb.

use leptos::prelude::*;
use leptos_i18n::Locale as _;

use crate::appearance::{AppearanceSwitcher, AppearanceSwitcherTexts, apply_script};
use crate::assets;
use crate::translations::Locale;
use crate::translations::i18n::{td, td_string};

/// One entry of the breadcrumb.
pub(crate) struct Crumb {
    pub(crate) label: String,
    pub(crate) href: String,
}

/// A whole page with header and breadcrumb. The last entry of the breadcrumb is the page itself.
#[component]
pub(crate) fn Page(
    locale: Locale,
    title: String,
    breadcrumb: Vec<Crumb>,
    children: Children,
) -> impl IntoView {
    let options = LeptosOptions::builder()
        .output_name(assets::OUTPUT_NAME)
        .site_pkg_dir(assets::URL_DIRECTORY)
        .build();
    view! {
        <!DOCTYPE html>
        <html lang=locale.as_str()>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{title}</title>
                // Before the stylesheet, so that the stored theme and mode apply from the first paint.
                <script inner_html=apply_script()></script>
                <link
                    rel="stylesheet"
                    href=format!("/{}/{}.css", assets::URL_DIRECTORY, assets::OUTPUT_NAME)
                />
                <HydrationScripts options islands=true/>
            </head>
            <body>
                <a
                    href="#main"
                    class="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:bg-panel focus:p-2"
                >
                    {td!(locale, layout.skip_to_content)}
                </a>
                // Wraps on narrow screens, so that no page scrolls sideways on a phone.
                <header class="flex min-h-14 flex-wrap items-center gap-x-6 gap-y-2 border-b border-border bg-panel px-6 py-2">
                    <a href="/" class="text-lg font-semibold whitespace-nowrap text-text">
                        {td!(locale, product_name)}
                    </a>
                    <div class="ml-auto">
                        <AppearanceSwitcher texts=AppearanceSwitcherTexts::new(locale)/>
                    </div>
                </header>
                <main id="main" class="w-full max-w-[1080px] px-8 pt-6 pb-8">
                    <Breadcrumb label=td_string!(locale, layout.breadcrumb_label).to_string() crumbs=breadcrumb/>
                    {children()}
                </main>
            </body>
        </html>
    }
}

#[component]
fn Breadcrumb(label: String, crumbs: Vec<Crumb>) -> impl IntoView {
    let last = crumbs.len().saturating_sub(1);
    view! {
        <nav aria-label=label>
            <ol class="flex gap-2 text-sm">
                {crumbs
                    .into_iter()
                    .enumerate()
                    .map(|(index, crumb)| {
                        let current = index == last;
                        view! {
                            <li class="flex gap-2 not-first:before:text-text-muted not-first:before:content-['›']">
                                <a
                                    href=crumb.href
                                    aria-current=current.then_some("page")
                                    class=if current { "font-medium text-text" } else { "text-text-muted" }
                                >
                                    {crumb.label}
                                </a>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </nav>
    }
}
