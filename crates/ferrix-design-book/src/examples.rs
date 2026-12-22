//! The examples of every component in `ferrix_web::components`. A test fails if a component has
//! none. The texts in examples are English sample content, see `docs/architecture.md`.

use ferrix_web::components::*;
use leptos::prelude::*;

/// A component with its examples, in the order the design book shows them.
pub struct Component {
    /// Its name in `ferrix_web::components`.
    pub name: &'static str,
    /// Part of the address of its examples, which must stay the same.
    pub slug: &'static str,
    pub examples: Vec<Example>,
}

/// One component in one variant or state. Several elements are shown side by side, so an example
/// needs no classes of its own, which the CSS of the product would not contain.
pub struct Example {
    /// The last part of its address, which must stay the same so that screenshots can be compared.
    pub slug: &'static str,
    pub title: &'static str,
    pub view: fn() -> AnyView,
}

impl Component {
    /// The address of the page of one of its examples, relative to the root of the website. Pages
    /// at this address lead back to the root with [`EXAMPLE_TO_ROOT`].
    pub fn address(&self, example: &Example) -> String {
        format!("{}/{}/", self.slug, example.slug)
    }
}

/// The way from the page of an example back to the root of the website.
pub(crate) const EXAMPLE_TO_ROOT: &str = "../..";

/// Every component that has examples.
pub fn components() -> Vec<Component> {
    vec![button(), link(), icon(), badge()]
}

fn button() -> Component {
    Component {
        name: "Button",
        slug: "button",
        examples: vec![
            Example {
                slug: "primary",
                title: "Primary",
                view: || {
                    view! { <Button variant=ButtonVariant::Primary>"Merge"</Button> }.into_any()
                },
            },
            Example {
                slug: "secondary",
                title: "Secondary",
                view: || view! { <Button>"Cancel"</Button> }.into_any(),
            },
            Example {
                slug: "danger",
                title: "Danger",
                view: || {
                    view! { <Button variant=ButtonVariant::Danger>"Delete project"</Button> }
                        .into_any()
                },
            },
            Example {
                slug: "disabled",
                title: "Disabled",
                view: || {
                    view! {
                        <Button variant=ButtonVariant::Primary disabled=true>"Merge"</Button>
                        <Button disabled=true>"Cancel"</Button>
                        <Button variant=ButtonVariant::Danger disabled=true>"Delete project"</Button>
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn icon() -> Component {
    Component {
        name: "Icon",
        slug: "icon",
        examples: vec![
            Example {
                slug: "all",
                title: "All icons, decorative",
                view: || {
                    view! {
                        <Icon name=IconName::Check/>
                        <Icon name=IconName::Cross/>
                        <Icon name=IconName::Clock/>
                        <Icon name=IconName::Info/>
                        <Icon name=IconName::Dot/>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "labelled",
                title: "With a label, for screen readers",
                view: || view! { <Icon name=IconName::Cross label="Failed"/> }.into_any(),
            },
        ],
    }
}

fn link() -> Component {
    Component {
        name: "Link",
        slug: "link",
        examples: vec![
            Example {
                slug: "standard",
                title: "Standard",
                view: || view! { <Link href="#">"Show the pipeline"</Link> }.into_any(),
            },
            Example {
                slug: "quiet",
                title: "Quiet",
                view: || {
                    view! { <Link href="#" variant=LinkVariant::Quiet>"acme/backend"</Link> }
                        .into_any()
                },
            },
            Example {
                slug: "current",
                title: "Current page",
                view: || view! { <Link href="#" current=true>"Merge requests"</Link> }.into_any(),
            },
        ],
    }
}

fn badge() -> Component {
    Component {
        name: "Badge",
        slug: "badge",
        examples: vec![
            Example {
                slug: "success",
                title: "Success",
                view: || view! { <Badge variant=BadgeVariant::Success>"Passed"</Badge> }.into_any(),
            },
            Example {
                slug: "failure",
                title: "Failure",
                view: || view! { <Badge variant=BadgeVariant::Failure>"Failed"</Badge> }.into_any(),
            },
            Example {
                slug: "pending",
                title: "Pending",
                view: || {
                    view! { <Badge variant=BadgeVariant::Pending>"Running"</Badge> }.into_any()
                },
            },
            Example {
                slug: "info",
                title: "Info",
                view: || view! { <Badge variant=BadgeVariant::Info>"New"</Badge> }.into_any(),
            },
            Example {
                slug: "neutral",
                title: "Neutral",
                view: || {
                    view! {
                        <Badge variant=BadgeVariant::Neutral>"Draft"</Badge>
                        <Badge variant=BadgeVariant::Neutral>"12"</Badge>
                    }
                    .into_any()
                },
            },
        ],
    }
}
