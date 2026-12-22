use leptos::prelude::*;

/// Takes the place of a list or table that has no entries yet, such as "No merge requests yet".
/// The caller can add a sentence on what to do and an action, such as a [`super::Button`].
#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    /// What to do about it, below the title.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="flex w-full flex-col items-center gap-2 rounded-lg border border-dashed border-border-strong px-6 py-8 text-center">
            <p class="text-lg font-semibold">{title}</p>
            {children
                .map(|children| {
                    view! {
                        <div class="flex flex-col items-center gap-4 text-text-muted">
                            {children()}
                        </div>
                    }
                })}
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    #[test]
    fn an_empty_state_shows_its_title_and_what_the_caller_adds() {
        let empty = html(|| {
            view! {
                <EmptyState title="No merge requests yet">
                    "Push a branch to open one."
                </EmptyState>
            }
        });

        assert!(empty.contains("No merge requests yet"), "{empty}");
        assert!(empty.contains("Push a branch to open one."), "{empty}");
    }
}
