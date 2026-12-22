use leptos::prelude::*;

/// The icons that [`Icon`] can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Check,
    Cross,
    Clock,
    Info,
    Warning,
    Dot,
    ChevronDown,
}

impl IconName {
    /// The shapes in a 16 × 16 box, drawn with the colour of the text. Fixed strings, never input.
    fn shapes(self) -> &'static str {
        match self {
            Self::Check => r#"<path d="M3.5 8.5l3 3 6-7"/>"#,
            Self::Cross => r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>"#,
            Self::Clock => r#"<circle cx="8" cy="8" r="6"/><path d="M8 4.5V8l2.5 1.5"/>"#,
            Self::Info => r#"<circle cx="8" cy="8" r="6"/><path d="M8 7.5V11M8 5h.01"/>"#,
            Self::Warning => r#"<path d="M8 2.5l6 11H2z"/><path d="M8 6.5V9.5M8 11.5h.01"/>"#,
            Self::Dot => r#"<circle cx="8" cy="8" r="3" fill="currentColor"/>"#,
            Self::ChevronDown => r#"<path d="M4.5 6.5L8 10l3.5-3.5"/>"#,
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
            viewBox="0 0 16 16"
            width="16"
            height="16"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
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
