use leptos::prelude::*;

/// How a [`Link`] stands out from the text around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkVariant {
    /// Underlined, for links in running text: they have the colour of the text, so nothing else
    /// tells them apart from it.
    #[default]
    Standard,
    /// Underlined only on hover. Only for navigation and lists, whose place shows that they are
    /// links.
    Quiet,
}

impl LinkVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Standard => {
                "rounded-sm text-accent underline decoration-1 underline-offset-3 transition-[text-decoration-thickness] hover:decoration-2"
            }
            Self::Quiet => "rounded-sm text-text no-underline underline-offset-3 hover:underline",
        }
    }
}

/// A native `<a>`, which mouse, keyboard and screen readers can use.
#[component]
pub fn Link(
    #[prop(into)] href: String,
    #[prop(optional)] variant: LinkVariant,
    /// Whether it leads to the page that shows it, as in navigation.
    #[prop(optional)]
    current: bool,
    children: Children,
) -> impl IntoView {
    // The current page is shown as text, and following the link again does nothing new.
    let class = if current {
        "rounded-sm font-medium text-text no-underline"
    } else {
        variant.class()
    };
    view! {
        <a href=href aria-current=current.then_some("page") class=class>
            {children()}
        </a>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn a_link_to_the_current_page_says_so_to_screen_readers() {
        let html = html(|| view! { <Link href="/" current=true>"Home"</Link> });

        assert!(html.contains(r#"aria-current="page""#), "{html}");
    }

    #[test]
    fn another_link_is_not_marked_as_current() {
        let html = html(|| view! { <Link href="/">"Home"</Link> });

        assert!(!html.contains("aria-current"), "{html}");
    }
}
