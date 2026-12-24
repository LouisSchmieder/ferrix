use leptos::prelude::*;

use super::button::{Button, ButtonVariant};

/// A button that asks before it posts a form: it opens a modal `<dialog>` of the browser, which
/// keeps the focus inside, closes with Escape and returns the focus to the button. Invoker
/// commands of the browser open and close it, so it needs no WASM. The focus starts on cancel.
#[component]
pub fn ConfirmDialog(
    /// Unique on the page: the buttons find the dialog by it.
    #[prop(into)]
    id: String,
    /// The text of the button that opens the dialog.
    #[prop(into)]
    trigger: String,
    /// The question, which also names the dialog for screen readers.
    #[prop(into)]
    title: String,
    /// The text of the button that confirms and posts the form.
    #[prop(into)]
    confirm: String,
    /// The text of the button that closes the dialog without doing anything.
    #[prop(into)]
    cancel: String,
    /// Where the confirmed form is posted.
    #[prop(into)]
    action: String,
    /// Whether the action deletes something or cannot be undone.
    #[prop(optional)]
    danger: bool,
    /// What happens on confirming. Hidden form fields go here too.
    children: Children,
) -> impl IntoView {
    let (trigger_variant, confirm_variant) = if danger {
        (ButtonVariant::Danger, ButtonVariant::Danger)
    } else {
        (ButtonVariant::Secondary, ButtonVariant::Primary)
    };
    // Each attribute gets its own copy: the view takes them in an order of its own.
    let title_id = format!("{id}-title");
    let message_id = format!("{id}-message");
    let (labelled_by, described_by) = (title_id.clone(), message_id.clone());
    let (opens, closes) = (id.clone(), id.clone());
    view! {
        <Button
            variant=trigger_variant
            attr:commandfor=opens
            attr:command="show-modal"
            attr:aria-haspopup="dialog"
        >
            {trigger}
        </Button>
        <dialog
            id=id
            aria-labelledby=labelled_by
            aria-describedby=described_by
            class="m-auto w-110 max-w-[calc(100%-(--spacing(8)))] rounded-lg border border-border bg-panel p-6 text-text shadow-sm backdrop:bg-page/80"
        >
            <form method="post" action=action>
                <h2 id=title_id class="m-0 text-lg font-semibold">
                    {title}
                </h2>
                <div id=message_id class="mt-2 text-text-muted">
                    {children()}
                </div>
                <div class="mt-6 flex justify-end gap-2">
                    <Button attr:commandfor=closes attr:command="close" attr:autofocus=true>
                        {cancel}
                    </Button>
                    <Button variant=confirm_variant submit=true>
                        {confirm}
                    </Button>
                </div>
            </form>
        </dialog>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;

    /// The HTML without the empty comments that Leptos puts where nothing is shown.
    fn dialog(danger: bool) -> String {
        let html = html(|| {
            view! {
                <ConfirmDialog
                    id="delete-project"
                    trigger="Delete project"
                    title="Delete acme/backend?"
                    confirm="Delete"
                    cancel="Keep it"
                    action="/acme/backend/delete"
                    danger
                >
                    "This cannot be undone."
                </ConfirmDialog>
            }
        });
        html.replace("<!>", "")
    }

    /// The start tag of the first element that contains the text, with its attributes.
    fn tag_before(html: &str, text: &str) -> String {
        let end = html.find(text).unwrap_or_default();
        let start = html
            .get(..end)
            .and_then(|before| before.rfind('<'))
            .unwrap_or_default();
        html.get(start..end).unwrap_or_default().to_owned()
    }

    #[test]
    fn the_trigger_opens_the_dialog_as_a_modal_of_the_browser() {
        let html = dialog(false);

        let trigger = tag_before(&html, "Delete project");
        assert!(
            trigger.contains(r#"commandfor="delete-project""#),
            "{trigger}"
        );
        assert!(trigger.contains(r#"command="show-modal""#), "{trigger}");
        assert!(trigger.contains(r#"aria-haspopup="dialog""#), "{trigger}");
        assert!(html.contains(r#"<dialog id="delete-project""#), "{html}");
    }

    #[test]
    fn the_dialog_is_named_by_its_title_and_described_by_its_message() {
        let html = dialog(false);

        let dialog = tag_before(&html, "<form");
        assert!(
            dialog.contains(r#"aria-labelledby="delete-project-title""#),
            "{dialog}"
        );
        assert!(
            dialog.contains(r#"aria-describedby="delete-project-message""#),
            "{dialog}"
        );
        assert!(
            tag_before(&html, "Delete acme/backend?").contains(r#"id="delete-project-title""#),
            "{html}"
        );
        assert!(
            tag_before(&html, "This cannot be undone.").contains(r#"id="delete-project-message""#),
            "{html}"
        );
    }

    #[test]
    fn cancel_closes_the_dialog_and_has_the_focus_when_it_opens() {
        let html = dialog(false);

        let cancel = tag_before(&html, "Keep it");
        assert!(cancel.contains(r#"type="button""#), "{cancel}");
        assert!(
            cancel.contains(r#"commandfor="delete-project""#),
            "{cancel}"
        );
        assert!(cancel.contains(r#"command="close""#), "{cancel}");
        assert!(cancel.contains("autofocus"), "{cancel}");
    }

    #[test]
    fn confirm_posts_the_form_to_the_action() {
        let html = dialog(false);

        assert!(
            html.contains(r#"<form method="post" action="/acme/backend/delete""#),
            "{html}"
        );
        let confirm = tag_before(&html, "Delete<");
        assert!(confirm.contains(r#"type="submit""#), "{confirm}");
    }

    #[test]
    fn a_dangerous_action_has_danger_buttons() {
        let safe = dialog(false);
        let dangerous = dialog(true);
        let danger_class = "text-failure-fg";

        assert!(!safe.contains(danger_class), "{safe}");
        assert!(
            tag_before(&dangerous, "Delete project").contains(danger_class),
            "{dangerous}"
        );
        assert!(
            tag_before(&dangerous, "Delete<").contains(danger_class),
            "{dangerous}"
        );
    }
}
