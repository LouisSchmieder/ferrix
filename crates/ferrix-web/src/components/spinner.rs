use leptos::prelude::*;

use super::icon::{Icon, IconName};

/// Says that something is loading or running: a turning icon with a text next to it. The text says
/// the same without motion, because the icon stands still for whoever asks for reduced motion.
#[component]
pub fn Spinner(
    /// What is going on, such as "Loading the changes". Screen readers announce it when a script
    /// adds the spinner to the page.
    #[prop(into)]
    label: String,
) -> impl IntoView {
    view! {
        <p role="status" class="flex items-center gap-2 text-text-muted">
            <SpinningIcon/>
            {label}
        </p>
    }
}

/// The turning icon alone, for components that have a text of their own.
#[component]
pub(super) fn SpinningIcon() -> impl IntoView {
    view! {
        <span class="inline-flex shrink-0 animate-spin motion-reduce:animate-none">
            <Icon name=IconName::Loader/>
        </span>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn screen_readers_get_the_text_as_a_status_without_the_icon() {
        let html = html(|| view! { <Spinner label="Loading the changes"/> });

        assert!(html.starts_with(r#"<p role="status""#), "{html}");
        assert!(html.contains("Loading the changes"), "{html}");
        assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    }
}
