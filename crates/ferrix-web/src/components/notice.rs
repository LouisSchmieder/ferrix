use leptos::prelude::*;

use super::icon::{Icon, IconName};

/// What a [`Notice`] reports. Each variant has an icon of its own shape besides its colour, and the
/// title says the rest in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeVariant {
    Information,
    Success,
    Warning,
    Error,
}

impl NoticeVariant {
    fn icon(self) -> IconName {
        match self {
            Self::Information => IconName::Info,
            Self::Success => IconName::Check,
            Self::Warning => IconName::Warning,
            Self::Error => IconName::Cross,
        }
    }

    /// The background and the border, then the colour of the icon and the title.
    fn classes(self) -> (&'static str, &'static str) {
        match self {
            Self::Information => ("bg-info-bg border-info-fg", "text-info-fg"),
            Self::Success => ("bg-success-bg border-success-fg", "text-success-fg"),
            Self::Warning => ("bg-pending-bg border-pending-fg", "text-pending-fg"),
            Self::Error => ("bg-failure-bg border-failure-fg", "text-failure-fg"),
        }
    }
}

/// A message about the page or the last action, with a title and optional details below it.
///
/// It is not a live region: a screen reader announces it only when it reads the page. The title
/// should say what happened, such as "Pipeline failed", so that it does not depend on the colour.
#[component]
pub fn Notice(
    variant: NoticeVariant,
    #[prop(into)] title: String,
    /// Details below the title, such as a sentence or a link.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let (box_class, accent_class) = variant.classes();
    view! {
        <div class=format!(
            "flex w-full gap-3 rounded-md border border-l-4 px-4 py-3 text-text {box_class}",
        )>
            // Centred on the first line of the title, which is 21px high.
            <span class=format!("mt-[2.5px] {accent_class}")>
                <Icon name=variant.icon()/>
            </span>
            <div class="min-w-0">
                <p class=format!("font-semibold {accent_class}")>{title}</p>
                {children.map(|children| view! { <div class="mt-1">{children()}</div> })}
            </div>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn each_variant_has_an_icon_of_its_own_besides_the_title() {
        for (variant, icon) in [
            (NoticeVariant::Information, IconName::Info),
            (NoticeVariant::Success, IconName::Check),
            (NoticeVariant::Warning, IconName::Warning),
            (NoticeVariant::Error, IconName::Cross),
        ] {
            let notice = html(|| view! { <Notice variant title="Pipeline failed"/> });
            let expected = html(|| view! { <Icon name=icon/> });

            assert!(notice.contains(&expected), "{variant:?}: {notice}");
            assert!(notice.contains("Pipeline failed"), "{variant:?}: {notice}");
        }
    }

    #[test]
    fn a_notice_shows_the_details_of_the_caller() {
        let notice = html(|| {
            view! {
                <Notice variant=NoticeVariant::Warning title="Runner offline">
                    "Jobs wait until it is back."
                </Notice>
            }
        });

        assert!(notice.contains("Runner offline"), "{notice}");
        assert!(notice.contains("Jobs wait until it is back."), "{notice}");
    }
}
