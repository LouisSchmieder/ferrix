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
    vec![
        button(),
        link(),
        icon(),
        badge(),
        text_field(),
        text_area(),
        select(),
        checkbox(),
        dropdown_menu(),
        tabs(),
        confirm_dialog(),
    ]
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
                        <Icon name=IconName::ChevronDown/>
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

fn text_field() -> Component {
    Component {
        name: "TextField",
        slug: "text-field",
        examples: vec![
            Example {
                slug: "empty",
                title: "Empty",
                view: || {
                    view! {
                        <TextField
                            id="text-field-empty"
                            name="email"
                            label="Email"
                            kind=TextFieldKind::Email
                            autocomplete="email"
                            help="We send the invitation to this address."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "filled",
                title: "Filled",
                view: || {
                    view! {
                        <TextField
                            id="text-field-filled"
                            name="email"
                            label="Email"
                            kind=TextFieldKind::Email
                            autocomplete="email"
                            value="ada@example.com"
                            help="We send the invitation to this address."
                        />
                        <TextField
                            id="text-field-password"
                            name="password"
                            label="Password"
                            kind=TextFieldKind::Password
                            autocomplete="current-password"
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "disabled",
                title: "Disabled",
                view: || {
                    view! {
                        <TextField
                            id="text-field-disabled"
                            name="email"
                            label="Email"
                            value="ada@example.com"
                            help="Only an instance admin can change it."
                            disabled=true
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "error",
                title: "With an error",
                view: || {
                    view! {
                        <TextField
                            id="text-field-error"
                            name="email"
                            label="Email"
                            kind=TextFieldKind::Email
                            autocomplete="email"
                            value="ada@"
                            help="We send the invitation to this address."
                            error="Enter an email address such as ada@example.com."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "in-form",
                title: "In a form, with every kind of field",
                view: || {
                    view! {
                        <form method="get">
                            <TextField id="form-name" name="name" label="Name" autocomplete="name"/>
                            <TextArea id="form-message" name="message" label="Message"/>
                            <Select
                                id="form-role"
                                name="role"
                                label="Role"
                                options=roles()
                            />
                            <Checkbox id="form-notify" name="notify" label="Notify me"/>
                            <Button submit=true>"Send"</Button>
                        </form>
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn text_area() -> Component {
    Component {
        name: "TextArea",
        slug: "text-area",
        examples: vec![
            Example {
                slug: "empty",
                title: "Empty",
                view: || {
                    view! {
                        <TextArea
                            id="text-area-empty"
                            name="description"
                            label="Description"
                            help="Shown on the page of the project."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "filled",
                title: "Filled",
                view: || {
                    view! {
                        <TextArea
                            id="text-area-filled"
                            name="description"
                            label="Description"
                            value="Shows </textarea> in comments as text.\nDeployed on every merge."
                            help="Shown on the page of the project."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "disabled",
                title: "Disabled",
                view: || {
                    view! {
                        <TextArea
                            id="text-area-disabled"
                            name="description"
                            label="Description"
                            value="The backend of the shop."
                            help="Only maintainers can change it."
                            disabled=true
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "error",
                title: "With an error",
                view: || {
                    view! {
                        <TextArea
                            id="text-area-error"
                            name="description"
                            label="Description"
                            value="The backend of the shop, with far too many words."
                            help="Shown on the page of the project."
                            error="Shorten the description to 20 characters."
                        />
                    }
                    .into_any()
                },
            },
        ],
    }
}

/// The choices of the examples of a select, the first one empty.
fn roles() -> Vec<SelectOption> {
    vec![
        SelectOption::new("", "Choose a role"),
        SelectOption::new("reader", "Reader"),
        SelectOption::new("developer", "Developer"),
        SelectOption::new("maintainer", "Maintainer"),
    ]
}

fn select() -> Component {
    Component {
        name: "Select",
        slug: "select",
        examples: vec![
            Example {
                slug: "empty",
                title: "Empty",
                view: || {
                    view! {
                        <Select
                            id="select-empty"
                            name="role"
                            label="Role"
                            options=roles()
                            help="Decides what the member may do."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "filled",
                title: "Filled",
                view: || {
                    view! {
                        <Select
                            id="select-filled"
                            name="role"
                            label="Role"
                            options=roles()
                            value="developer"
                            help="Decides what the member may do."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "disabled",
                title: "Disabled",
                view: || {
                    view! {
                        <Select
                            id="select-disabled"
                            name="role"
                            label="Role"
                            options=roles()
                            value="maintainer"
                            help="Members cannot change their own role."
                            disabled=true
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "error",
                title: "With an error",
                view: || {
                    view! {
                        <Select
                            id="select-error"
                            name="role"
                            label="Role"
                            options=roles()
                            help="Decides what the member may do."
                            error="Choose a role for the new member."
                        />
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn checkbox() -> Component {
    Component {
        name: "Checkbox",
        slug: "checkbox",
        examples: vec![
            Example {
                slug: "empty",
                title: "Empty",
                view: || {
                    view! {
                        <Checkbox
                            id="checkbox-empty"
                            name="notify"
                            label="Notify me about new merge requests"
                            help="By email, at most once a day."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "filled",
                title: "Checked",
                view: || {
                    view! {
                        <Checkbox
                            id="checkbox-filled"
                            name="notify"
                            label="Notify me about new merge requests"
                            help="By email, at most once a day."
                            checked=true
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "disabled",
                title: "Disabled",
                view: || {
                    view! {
                        <Checkbox
                            id="checkbox-disabled"
                            name="notify"
                            label="Notify me about new merge requests"
                            help="Your instance admin turned email off."
                            disabled=true
                        />
                        <Checkbox
                            id="checkbox-disabled-checked"
                            name="mentions"
                            label="Notify me when someone mentions me"
                            checked=true
                            disabled=true
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "error",
                title: "With an error",
                view: || {
                    view! {
                        <Checkbox
                            id="checkbox-error"
                            name="terms"
                            label="I accept the terms of use"
                            error="Accept the terms of use to continue."
                        />
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn dropdown_menu() -> Component {
    Component {
        name: "DropdownMenu",
        slug: "dropdown-menu",
        examples: vec![Example {
            slug: "links",
            title: "Links",
            view: || {
                view! {
                    <DropdownMenu id="project-menu" label="Project">
                        <MenuLink slot href="#settings">"Settings"</MenuLink>
                        <MenuLink slot href="#members">"Members"</MenuLink>
                        <MenuLink slot href="#webhooks">"Webhooks"</MenuLink>
                    </DropdownMenu>
                }
                .into_any()
            },
        }],
    }
}

fn tabs() -> Component {
    Component {
        name: "Tabs",
        slug: "tabs",
        examples: vec![Example {
            slug: "pages",
            title: "Pages, one of them current",
            view: || {
                view! {
                    <Tabs label="Merge request">
                        <Tab slot href="#overview" current=true>"Overview"</Tab>
                        <Tab slot href="#commits">
                            "Commits"
                            <Badge variant=BadgeVariant::Neutral>"12"</Badge>
                        </Tab>
                        <Tab slot href="#changes">"Changes"</Tab>
                        <Tab slot href="#pipelines">"Pipelines"</Tab>
                    </Tabs>
                }
                .into_any()
            },
        }],
    }
}

fn confirm_dialog() -> Component {
    Component {
        name: "ConfirmDialog",
        slug: "confirm-dialog",
        examples: vec![
            Example {
                slug: "danger",
                title: "Danger",
                view: || {
                    view! {
                        <ConfirmDialog
                            id="delete-project"
                            trigger="Delete project"
                            title="Delete acme/backend?"
                            confirm="Delete project"
                            cancel="Cancel"
                            action="#deleted"
                            danger=true
                        >
                            "Its repository, merge requests and reports are deleted. This cannot be undone."
                        </ConfirmDialog>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "standard",
                title: "Standard",
                view: || {
                    view! {
                        <ConfirmDialog
                            id="close-merge-request"
                            trigger="Close merge request"
                            title="Close this merge request?"
                            confirm="Close merge request"
                            cancel="Cancel"
                            action="#closed"
                        >
                            "It can be reopened later."
                        </ConfirmDialog>
                    }
                    .into_any()
                },
            },
        ],
    }
}
