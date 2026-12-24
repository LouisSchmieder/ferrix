#[cfg(feature = "ssr")]
pub(crate) mod invitation;

use leptos::prelude::*;

/// Shows nothing and sets `data-loaded` once it runs in the browser.
#[island]
fn LoadedMarker() -> impl IntoView {
    let loaded = RwSignal::new(false);
    // Effects do not run on the server.
    Effect::new(move |_| loaded.set(true));
    view! { <span hidden data-loaded=move || loaded.get().then_some("true")></span> }
}

#[cfg(feature = "ssr")]
#[component]
pub(crate) fn StartPage() -> impl IntoView {
    use crate::layout::{Crumb, Page};
    use crate::translations::{i18n::*, request_locale};

    let locale = request_locale();
    let breadcrumb = vec![Crumb {
        label: td_string!(locale, start_page.breadcrumb).to_string(),
        href: "/".to_owned(),
    }];
    view! {
        <Page locale title=td_string!(locale, product_name).to_string() breadcrumb>
            <h1 class="mt-2 text-2xl font-semibold">{td!(locale, product_name)}</h1>
            <LoadedMarker/>
        </Page>
    }
}
