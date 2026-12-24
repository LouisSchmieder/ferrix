use leptos::prelude::*;

/// The icons that [`Icon`] can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Check,
    Cross,
    Clock,
    Info,
    Warning,
    ChevronDown,
    Copy,
    Loader,
}

impl IconName {
    /// The shapes of the icon in a 24 × 24 box, copied from Lucide, drawn with the colour of the text.
    /// `crates/ferrix-web/icons/README.md` says how to add one. Fixed strings, never input.
    fn shapes(self) -> &'static str {
        match self {
            Self::Check => r#"<path d="M20 6 9 17l-5-5"/>"#,
            // `x`
            Self::Cross => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
            Self::Clock => r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#,
            Self::Info => {
                r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#
            }
            // `triangle-alert`
            Self::Warning => {
                r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#
            }
            Self::ChevronDown => r#"<path d="m6 9 6 6 6-6"/>"#,
            Self::Copy => {
                r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#
            }
            // `loader-circle`
            Self::Loader => r#"<path d="M21 12a9 9 0 1 1-6.219-8.56"/>"#,
        }
    }
}

/// A small icon in the colour of the text around it, 16px wide.
#[component]
pub fn Icon(
    name: IconName,
    /// What the icon says on its own. Without one it only decorates a text that says the same,
    /// and screen readers skip it.
    #[prop(optional, into)]
    label: Option<String>,
) -> impl IntoView {
    let hidden = label.is_none().then_some("true");
    let role = label.is_some().then_some("img");
    view! {
        <svg
            viewBox="0 0 24 24"
            width="16"
            height="16"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="shrink-0"
            aria-hidden=hidden
            role=role
            aria-label=label
            inner_html=name.shapes()
        ></svg>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn an_icon_without_a_label_is_hidden_from_screen_readers() {
        let html = html(|| view! { <Icon name=IconName::Check/> });

        assert!(html.contains(r#"aria-hidden="true""#), "{html}");
        assert!(!html.contains("role="), "{html}");
    }

    #[test]
    fn an_icon_with_a_label_is_an_image_with_that_label() {
        let html = html(|| view! { <Icon name=IconName::Cross label="Failed"/> });

        assert!(html.contains(r#"role="img""#), "{html}");
        assert!(html.contains(r#"aria-label="Failed""#), "{html}");
        assert!(!html.contains("aria-hidden"), "{html}");
    }
}
