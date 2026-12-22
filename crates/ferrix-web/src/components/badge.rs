use leptos::prelude::*;

use super::icon::{Icon, IconName};

/// What a [`Badge`] reports. Status colours appear only together with an icon or a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeVariant {
    Success,
    Failure,
    Pending,
    Info,
    /// No status, such as a draft or a count; without an icon.
    Neutral,
}

impl BadgeVariant {
    fn icon(self) -> Option<IconName> {
        match self {
            Self::Success => Some(IconName::Check),
            Self::Failure => Some(IconName::Cross),
            Self::Pending => Some(IconName::Clock),
            Self::Info => Some(IconName::Info),
            Self::Neutral => None,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Success => "bg-success-bg text-success-fg",
            Self::Failure => "bg-failure-bg text-failure-fg",
            Self::Pending => "bg-pending-bg text-pending-fg",
            Self::Info => "bg-info-bg text-info-fg",
            Self::Neutral => "bg-neutral-bg text-neutral-fg",
        }
    }
}

/// A short label for a status or a count.
#[component]
pub fn Badge(variant: BadgeVariant, children: Children) -> impl IntoView {
    view! {
        <span class=format!(
            "inline-flex h-[22px] items-center gap-1 rounded-sm px-2 text-xs font-medium whitespace-nowrap [&>svg]:size-3 {}",
            variant.class(),
        )>
            {variant.icon().map(|name| view! { <Icon name/> })}
            {children()}
        </span>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn a_status_has_its_icon_besides_the_text() {
        for (variant, icon) in [
            (BadgeVariant::Success, IconName::Check),
            (BadgeVariant::Failure, IconName::Cross),
            (BadgeVariant::Pending, IconName::Clock),
            (BadgeVariant::Info, IconName::Info),
        ] {
            let badge = html(|| view! { <Badge variant>"Text"</Badge> });
            let expected = html(|| view! { <Icon name=icon/> });

            assert!(badge.contains(&expected), "{variant:?}: {badge}");
            assert!(badge.contains("Text"), "{variant:?}: {badge}");
        }
    }

    #[test]
    fn a_neutral_badge_has_no_icon() {
        let badge = html(|| view! { <Badge variant=BadgeVariant::Neutral>"Draft"</Badge> });

        assert!(!badge.contains("<svg"), "{badge}");
    }
}
