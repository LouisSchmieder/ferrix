use leptos::prelude::*;

/// A raised area for what belongs together, such as a form or one group of settings. It is as wide
/// as its surroundings allow. The parts of its content stand one below the other.
#[component]
pub fn Card(
    /// The heading of the card, an `<h2>`.
    #[prop(optional, into)]
    title: Option<String>,
    /// What the card is about, below the title.
    #[prop(optional, into)]
    description: Option<String>,
    #[prop(optional)] card_footer: Option<CardFooter>,
    children: Children,
) -> impl IntoView {
    let title = title.map(|title| {
        view! { <h2 class="text-lg font-semibold">{title}</h2> }
    });
    let description = description.map(|description| {
        view! { <p class="text-text-muted">{description}</p> }
    });
    let header = (title.is_some() || description.is_some()).then(|| {
        view! {
            <div class="flex flex-col gap-1">
                {title}
                {description}
            </div>
        }
    });
    let footer = card_footer.map(|CardFooter { children }| {
        view! { <div class="flex flex-wrap justify-end gap-2">{children()}</div> }
    });
    view! {
        <div class="flex w-full flex-col gap-6 rounded-lg border border-border bg-panel p-6 text-text shadow-sm">
            {header}
            <div class="flex flex-col gap-4">{children()}</div>
            {footer}
        </div>
    }
}

/// The actions of a [`Card`], at its end on the right, the main action last:
/// `<CardFooter slot>…</CardFooter>`. To submit a form with one of them, put the `<form>` around the
/// card.
#[slot]
pub struct CardFooter {
    children: Children,
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::Button;
    use crate::components::tests::html;

    #[test]
    fn title_description_content_and_actions_follow_each_other() {
        let html = html(|| {
            view! {
                <Card title="Visibility" description="Who can read the project.">
                    <p>"Only members."</p>
                    <CardFooter slot>
                        <Button>"Change"</Button>
                    </CardFooter>
                </Card>
            }
        });

        let positions: Vec<Option<usize>> = [
            ">Visibility</h2>",
            ">Who can read the project.</p>",
            ">Only members.</p>",
            "<button",
        ]
        .into_iter()
        .map(|part| html.find(part))
        .collect();
        assert!(positions.iter().all(Option::is_some), "{html}");
        assert!(positions.is_sorted(), "{html}");
    }

    #[test]
    fn a_card_with_content_only_has_no_heading() {
        let html = html(|| view! { <Card>"Only members."</Card> });

        assert!(!html.contains("<h2"), "{html}");
        assert!(!html.contains("<p"), "{html}");
        assert!(html.contains("Only members."), "{html}");
    }
}
