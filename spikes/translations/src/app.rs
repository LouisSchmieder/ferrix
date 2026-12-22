//! One page with one island. The page shows texts with a placeholder, a plural, a date and a number,
//! and `server_only_marker`, which no island uses. The island `Pipeline` shows the same kinds of
//! text and changes its plural on a click.
//!
//! - With `library`, the island translates itself with `leptos_i18n`.
//! - Without, the server passes it translated texts as props; a click asks the server for the
//!   new plural, because the WASM has no plural rules.
//! - With `plain`, the island has fixed English texts: the baseline without any translation.
//!
//! These three cases split `body`, `Pipeline` and the server function by `cfg`.

use leptos::prelude::*;

#[cfg(feature = "ssr")]
pub fn page() -> impl IntoView {
    use crate::i18n::*;

    let locale = request_locale();
    let options = LeptosOptions::builder().output_name("translations").site_pkg_dir("pkg").build();
    view! {
        <!DOCTYPE html>
        <html lang=locale.as_str()>
            <head>
                <meta charset="utf-8"/>
                <title>{td_string!(locale, page_title, number = 89).to_string()}</title>
                <HydrationScripts options islands=true/>
            </head>
            <body>{body(locale)}</body>
        </html>
    }
}

/// The page's own texts, rendered only on the server.
#[cfg(feature = "ssr")]
fn page_texts(locale: crate::i18n::Locale) -> impl IntoView {
    use crate::i18n::*;
    use leptos_i18n::reexports::icu::datetime::input::Date;

    let opened = move || Date::try_new_iso(2026, 12, 1).unwrap().to_any();
    view! {
        <p id="signed-in">{td!(locale, signed_in_as, name = || "Ada")}</p>
        <p id="open">{td!(locale, open_merge_requests, count = || 3)}</p>
        <p id="opened">{td!(locale, opened_on, date = opened)}</p>
        <p id="lines">{td!(locale, lines_changed, lines = || 12345)}</p>
        <p id="marker">{td!(locale, server_only_marker)}</p>
    }
}

#[cfg(all(feature = "ssr", feature = "library"))]
fn body(locale: crate::i18n::Locale) -> impl IntoView {
    use crate::i18n::*;

    view! {
        // An island itself: the islands below read the locale from its context.
        <I18nContextProvider set_lang_attr_on_html=false enable_cookie=false>
            <main>
                {page_texts(locale)}
                <Pipeline failed=1 year=2026 month=12 day=22 seconds=1834/>
            </main>
        </I18nContextProvider>
    }
}

#[cfg(all(feature = "ssr", feature = "plain"))]
fn body(locale: crate::i18n::Locale) -> impl IntoView {
    view! {
        <main>
            {page_texts(locale)}
            <Pipeline failed=1/>
        </main>
    }
}

#[cfg(all(feature = "ssr", not(feature = "library"), not(feature = "plain")))]
fn body(locale: crate::i18n::Locale) -> impl IntoView {
    use crate::i18n::*;
    use leptos_i18n::reexports::icu::datetime::input::Date;

    let finished = Date::try_new_iso(2026, 12, 22).unwrap().to_any();
    view! {
        <main>
            {page_texts(locale)}
            <Pipeline
                locale=locale.as_str().to_owned()
                failed=1
                heading=td_string!(locale, island_heading).to_string()
                failed_text=td_string!(locale, failed_statuses, count = 1).to_string()
                finished=td_string!(locale, finished_on, date = finished).to_string()
                duration=td_string!(locale, duration, seconds = 1834).to_string()
                button=td_string!(locale, fail_one_more).to_string()
            />
        </main>
    }
}

/// The best match for the `Accept-Language` header.
#[cfg(feature = "ssr")]
fn request_locale() -> crate::i18n::Locale {
    use leptos_i18n::Locale as _;

    let header = use_context::<axum::http::request::Parts>()
        .and_then(|parts| parts.headers.get("accept-language")?.to_str().ok().map(str::to_owned))
        .unwrap_or_default();
    let accepted: Vec<&str> = header
        .split(',')
        .filter_map(|entry| entry.split(';').next())
        .map(str::trim)
        .collect();
    crate::i18n::Locale::find_locale(&accepted)
}

#[cfg(feature = "library")]
#[island]
fn Pipeline(failed: u32, year: i32, month: u8, day: u8, seconds: u32) -> impl IntoView {
    use crate::i18n::*;
    use leptos_i18n::reexports::icu::datetime::input::Date;

    let i18n = use_i18n();
    let failed = RwSignal::new(failed);
    let finished = move || Date::try_new_iso(year, month, day).unwrap().to_any();
    view! {
        <section data-island="pipeline">
            <h2>{t!(i18n, island_heading)}</h2>
            <p id="failed">{t!(i18n, failed_statuses, count = move || failed.get())}</p>
            {(!cfg!(feature = "no-island-date"))
                .then(|| view! { <p id="finished">{t!(i18n, finished_on, date = finished)}</p> })}
            <p id="duration">{t!(i18n, duration, seconds = move || seconds)}</p>
            <button on:click=move |_| failed.update(|count| *count += 1)>
                {t!(i18n, fail_one_more)}
            </button>
        </section>
    }
}

#[cfg(feature = "plain")]
#[island]
fn Pipeline(failed: u32) -> impl IntoView {
    let failed = RwSignal::new(failed);
    let text = move || match failed.get() {
        1 => "1 commit status failed".to_owned(),
        count => format!("{count} commit statuses failed"),
    };
    view! {
        <section data-island="pipeline">
            <h2>"Pipeline"</h2>
            <p id="failed">{text}</p>
            <p id="finished">"Finished on December 22, 2026"</p>
            <p id="duration">"Took 1,834 seconds"</p>
            <button on:click=move |_| failed.update(|count| *count += 1)>"Fail one more commit status"</button>
        </section>
    }
}

#[cfg(not(any(feature = "library", feature = "plain")))]
#[island]
fn Pipeline(
    locale: String,
    failed: u32,
    heading: String,
    failed_text: String,
    finished: String,
    duration: String,
    button: String,
) -> impl IntoView {
    let count = RwSignal::new(failed);
    let text = RwSignal::new(failed_text);
    let on_click = move |_| {
        count.update(|count| *count += 1);
        let (locale, count) = (locale.clone(), count.get_untracked());
        leptos::task::spawn_local(async move {
            if let Ok(new_text) = failed_statuses_text(locale, count).await {
                text.set(new_text);
            }
        });
    };
    view! {
        <section data-island="pipeline">
            <h2>{heading}</h2>
            <p id="failed">{move || text.get()}</p>
            <p id="finished">{finished}</p>
            <p id="duration">{duration}</p>
            <button on:click=on_click>{button}</button>
        </section>
    }
}

#[cfg(not(any(feature = "library", feature = "plain")))]
#[server]
async fn failed_statuses_text(locale: String, count: u32) -> Result<String, ServerFnError> {
    use crate::i18n::*;
    use std::str::FromStr;

    let locale = Locale::from_str(&locale).unwrap_or_default();
    Ok(td_string!(locale, failed_statuses, count = count).to_string())
}
