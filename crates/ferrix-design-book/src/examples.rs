//! The examples of every component in `ferrix_web::components`. A test fails if a component has
//! none. The foundations, which the components are made of, come first. The texts in examples are
//! English sample content, see `docs/architecture.md`.

use ferrix_web::Locale;
use ferrix_web::components::*;
use leptos::prelude::*;

use crate::foundations::foundations;

/// A component with its examples, in the order the design book shows them, or the foundations.
pub struct Component {
    /// Its name in `ferrix_web::components`, unless it stands for the foundations.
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

/// The foundations and every component that has examples.
pub fn components() -> Vec<Component> {
    vec![
        foundations(),
        button(),
        icon_button(),
        link(),
        icon(),
        spinner(),
        card(),
        badge(),
        text_field(),
        text_area(),
        select(),
        checkbox(),
        switch(),
        copy_field(),
        dropdown_menu(),
        tabs(),
        confirm_dialog(),
        notice(),
        table(),
        empty_state(),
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
                slug: "ghost",
                title: "Ghost",
                view: || {
                    view! {
                        <Button variant=ButtonVariant::Ghost>"Show more"</Button>
                    }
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
                        <Button variant=ButtonVariant::Ghost disabled=true>"Show more"</Button>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "loading",
                title: "Loading",
                view: || {
                    view! {
                        <Button variant=ButtonVariant::Primary loading=true>"Merging"</Button>
                        <Button loading=true>"Checking"</Button>
                        <Button variant=ButtonVariant::Danger loading=true>"Deleting"</Button>
                        <Button variant=ButtonVariant::Ghost loading=true>"Loading more"</Button>
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn icon_button() -> Component {
    Component {
        name: "IconButton",
        slug: "icon-button",
        examples: vec![
            Example {
                slug: "ghost",
                title: "Ghost",
                view: || {
                    view! {
                        <IconButton label="Close">
                            <Icon name=IconName::Cross/>
                        </IconButton>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "variants",
                title: "With the other variants",
                view: || {
                    view! {
                        <IconButton label="Approve" variant=ButtonVariant::Primary>
                            <Icon name=IconName::Check/>
                        </IconButton>
                        <IconButton label="Copy" variant=ButtonVariant::Secondary>
                            <Icon name=IconName::Copy/>
                        </IconButton>
                        <IconButton label="Remove" variant=ButtonVariant::Danger>
                            <Icon name=IconName::Cross/>
                        </IconButton>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "disabled",
                title: "Disabled",
                view: || {
                    view! {
                        <IconButton label="Close" disabled=true>
                            <Icon name=IconName::Cross/>
                        </IconButton>
                        <IconButton label="Copy" variant=ButtonVariant::Secondary disabled=true>
                            <Icon name=IconName::Copy/>
                        </IconButton>
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn spinner() -> Component {
    Component {
        name: "Spinner",
        slug: "spinner",
        examples: vec![Example {
            slug: "standard",
            title: "Standard",
            view: || {
                view! {
                    <Spinner label="Loading the changes"/>
                }
                .into_any()
            },
        }],
    }
}

fn card() -> Component {
    Component {
        name: "Card",
        slug: "card",
        examples: vec![
            Example {
                slug: "content",
                title: "Content only",
                view: || {
                    view! {
                        <Card>
                            <p>"The pipeline has not started yet."</p>
                        </Card>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "actions",
                title: "With a title, a description and actions",
                view: || {
                    view! {
                        <Card title="Leave the project" description="You lose access to acme/backend.">
                            <p>"A maintainer can add you again at any time."</p>
                            <CardFooter slot>
                                <Button>"Cancel"</Button>
                                <Button variant=ButtonVariant::Danger>"Leave"</Button>
                            </CardFooter>
                        </Card>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "form",
                title: "With a form",
                view: || {
                    view! {
                        <form method="get">
                            <Card title="Merge requests" description="Applies to new merge requests.">
                                <TextField id="card-branch" name="branch" label="Target branch" value="main"/>
                                <Select id="card-role" name="role" label="Who may merge" options=roles() value="maintainer"/>
                                <Switch id="card-squash" name="squash" label="Squash commits" checked=true/>
                                <CardFooter slot>
                                    <Button variant=ButtonVariant::Primary submit=true>"Save"</Button>
                                </CardFooter>
                            </Card>
                        </form>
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
                        <Icon name=IconName::Warning/>
                        <Icon name=IconName::ChevronDown/>
                        <Icon name=IconName::Copy/>
                        <Icon name=IconName::Loader/>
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
                            <Switch id="form-squash" name="squash" label="Squash commits"/>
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
                slug: "long",
                title: "With a long text",
                view: || {
                    view! {
                        <TextArea
                            id="text-area-long"
                            name="description"
                            label="Description"
                            value="The backend of the shop.\n".repeat(30)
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
                slug: "long",
                title: "With a long choice",
                view: || {
                    view! {
                        <Select
                            id="select-long"
                            name="project"
                            label="Project"
                            options=vec![
                                SelectOption::new(
                                    "1",
                                    "acme/platform/payments/reconciliation-service-for-monthly-statements",
                                ),
                                SelectOption::new("2", "acme/backend"),
                            ]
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
            Example {
                slug: "error-checked",
                title: "Checked, with an error",
                view: || {
                    view! {
                        <Checkbox
                            id="checkbox-error-checked"
                            name="admin"
                            label="Give admin rights"
                            checked=true
                            error="Only an instance admin can give admin rights."
                        />
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn switch() -> Component {
    Component {
        name: "Switch",
        slug: "switch",
        examples: vec![
            Example {
                slug: "off",
                title: "Off",
                view: || {
                    view! {
                        <Switch
                            id="switch-off"
                            name="squash"
                            label="Squash commits"
                            help="Every merge request becomes a single commit."
                        />
                    }
                    .into_any()
                },
            },
            Example {
                slug: "on",
                title: "On",
                view: || {
                    view! {
                        <Switch
                            id="switch-on"
                            name="squash"
                            label="Squash commits"
                            help="Every merge request becomes a single commit."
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
                        <Switch
                            id="switch-disabled"
                            name="squash"
                            label="Squash commits"
                            help="Every merge request becomes a single commit."
                            disabled=true
                        />
                        <Switch
                            id="switch-disabled-on"
                            name="protected"
                            label="Protect the default branch"
                            checked=true
                            disabled=true
                        />
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn copy_field() -> Component {
    Component {
        name: "CopyField",
        slug: "copy-field",
        examples: vec![Example {
            slug: "link",
            title: "A link",
            view: || {
                view! {
                    <CopyField
                        id="copy-field-link"
                        label="Invitation link"
                        value="https://ferrix.example/-/invitation/4f1c2a90b7de4e55a3c8"
                        help="It works once and expires in 7 days."
                        texts=CopyFieldTexts::new(Locale::en)
                    />
                }
                .into_any()
            },
        }],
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

// Wider than a phone, so that the bar scrolls sideways there. Because it scrolls, the focus ring of
// a tab sits inside the tab: the bar would cut off a ring around it. On a phone, the last tab starts
// out of view unless the bar scrolls to the current one.
fn tabs() -> Component {
    Component {
        name: "Tabs",
        slug: "tabs",
        examples: vec![
            Example {
                slug: "pages",
                title: "Pages, one of them current",
                view: || merge_request_tabs(0),
            },
            Example {
                slug: "middle-current",
                title: "One in the middle current",
                view: || merge_request_tabs(2),
            },
            Example {
                slug: "last-current",
                title: "The last one current",
                view: || merge_request_tabs(3),
            },
        ],
    }
}

/// The tabs of a merge request, the one at `current` marked as current.
fn merge_request_tabs(current: usize) -> AnyView {
    view! {
        <Tabs label="Merge request">
            <Tab slot href="#overview" current=current == 0>"Overview"</Tab>
            <Tab slot href="#commits" current=current == 1>
                "Commits"
                <Badge variant=BadgeVariant::Neutral>"12"</Badge>
            </Tab>
            <Tab slot href="#changes" current=current == 2>"Changes"</Tab>
            <Tab slot href="#pipelines" current=current == 3>"Pipelines"</Tab>
        </Tabs>
    }
    .into_any()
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

fn notice() -> Component {
    Component {
        name: "Notice",
        slug: "notice",
        examples: vec![
            Example {
                slug: "information",
                title: "Information",
                view: || {
                    view! {
                        <Notice variant=NoticeVariant::Information title="Maintenance on Sunday">
                            "Pushes are paused from 02:00 to 03:00 UTC."
                        </Notice>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "success",
                title: "Success",
                view: || {
                    view! {
                        <Notice variant=NoticeVariant::Success title="Merged into main"/>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "warning",
                title: "Warning",
                view: || {
                    view! {
                        <Notice variant=NoticeVariant::Warning title="Pipeline outdated">
                            "The branch changed after the last run. "
                            <Link href="#">"Show the pipeline"</Link>
                        </Notice>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "error",
                title: "Error",
                view: || {
                    view! {
                        <Notice variant=NoticeVariant::Error title="Merge failed">
                            "The branch has conflicts with main. Resolve them and push again."
                        </Notice>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "long-text",
                title: "Long title and details, wrapped",
                view: || {
                    view! {
                        <Notice
                            variant=NoticeVariant::Warning
                            title="The pipeline of the target branch is still running, so the merge waits until it has finished and passed on the latest commit of main, which can take several minutes"
                        >
                            "The merge request stays open. Ferrix merges it as soon as the pipeline of main has passed, or tells you if it fails, so that nothing reaches main that has not been tested together with it."
                        </Notice>
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn table() -> Component {
    Component {
        name: "Table",
        slug: "table",
        examples: vec![
            Example {
                slug: "standard",
                title: "Standard",
                view: || {
                    view! {
                        <Table label="Pipelines">
                            <thead>
                                <tr>
                                    <th scope="col">"Branch"</th>
                                    <th scope="col">"Status"</th>
                                    <th scope="col">"Duration"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>"main"</td>
                                    <td><Badge variant=BadgeVariant::Success>"Passed"</Badge></td>
                                    <td>"4 min"</td>
                                </tr>
                                <tr>
                                    <td>"feat/login"</td>
                                    <td><Badge variant=BadgeVariant::Failure>"Failed"</Badge></td>
                                    <td>"2 min"</td>
                                </tr>
                                <tr>
                                    <td>"fix/typo"</td>
                                    <td><Badge variant=BadgeVariant::Pending>"Running"</Badge></td>
                                    <td>"1 min"</td>
                                </tr>
                            </tbody>
                        </Table>
                    }
                    .into_any()
                },
            },
            Example {
                slug: "long-content",
                title: "Long content, scrolls sideways",
                view: || {
                    view! {
                        <Table label="Commits">
                            <thead>
                                <tr>
                                    <th scope="col">"Commit"</th>
                                    <th scope="col">"Message"</th>
                                    <th scope="col">"Branch"</th>
                                    <th scope="col">"Author"</th>
                                    <th scope="col">"Status"</th>
                                    <th scope="col">"Date"</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>"3f9c2ab"</td>
                                    <td>"Keep the merge request open while the pipeline of the target branch is still running"</td>
                                    <td>"feat/1234-keep-merge-requests-open-while-target-pipelines-run"</td>
                                    <td>"Ada Lovelace"</td>
                                    <td><Badge variant=BadgeVariant::Success>"Passed"</Badge></td>
                                    <td>"22 December 2026, 14:03"</td>
                                </tr>
                                <tr>
                                    <td>"a71e04d"</td>
                                    <td>"Show the failed tests of every job in the cockpit of the merge request"</td>
                                    <td>"feat/1240-failed-tests-in-the-cockpit"</td>
                                    <td>"Grace Hopper"</td>
                                    <td><Badge variant=BadgeVariant::Failure>"Failed"</Badge></td>
                                    <td>"21 December 2026, 09:47"</td>
                                </tr>
                            </tbody>
                        </Table>
                    }
                    .into_any()
                },
            },
        ],
    }
}

fn empty_state() -> Component {
    Component {
        name: "EmptyState",
        slug: "empty-state",
        examples: vec![
            Example {
                slug: "title-only",
                title: "Title only",
                view: || view! { <EmptyState title="No pipelines yet"/> }.into_any(),
            },
            Example {
                slug: "with-action",
                title: "With a description and an action",
                view: || {
                    view! {
                        <EmptyState title="No merge requests yet">
                            <p>"Push a branch and open a merge request to see it here."</p>
                            <Button variant=ButtonVariant::Primary>"New merge request"</Button>
                        </EmptyState>
                    }
                    .into_any()
                },
            },
        ],
    }
}
