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
    use crate::assets;
    use crate::translations::{i18n::*, request_locale};

    let locale = request_locale();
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
                <title>{td_string!(locale, product_name).to_string()}</title>
                <link
                    rel="stylesheet"
                    href=format!("/{}/{}.css", assets::URL_DIRECTORY, assets::OUTPUT_NAME)
                />
                <HydrationScripts options islands=true/>
            </head>
            <body>
                <h1>{td!(locale, product_name)}</h1>
                <LoadedMarker/>
            </body>
        </html>
    }
}
