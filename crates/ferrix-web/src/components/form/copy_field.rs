use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::{CONTROL, Description, FIELD, LABEL, LINE};
use crate::components::button::ButtonVariant;
use crate::components::icon::{Icon, IconName};
use crate::components::icon_button::IconButton;

/// How long the button confirms that it copied.
#[cfg(feature = "hydrate")]
const CONFIRMATION: std::time::Duration = std::time::Duration::from_secs(2);

/// The texts of [`CopyField`] that are the same everywhere.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CopyFieldTexts {
    /// The name of the button.
    copy: String,
    /// What screen readers announce after copying.
    copied: String,
}

#[cfg(feature = "ssr")]
impl CopyFieldTexts {
    pub fn new(locale: crate::translations::Locale) -> Self {
        use crate::translations::i18n::td_string;
        Self {
            copy: td_string!(locale, copy_field.copy).to_string(),
            copied: td_string!(locale, copy_field.copied).to_string(),
        }
    }
}

/// A value to take elsewhere, such as a link or a token, with a button that copies it. The user can
/// select the value but not change it, and a form does not send it. Copying needs JavaScript, so the
/// button only appears once the island runs. If the browser refuses to copy, the button selects the
/// value instead.
#[island]
pub fn CopyField(
    /// Unique on the page.
    #[prop(into)]
    id: String,
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    /// What the value is for, shown below the field.
    #[prop(optional, into)]
    help: Option<String>,
    texts: CopyFieldTexts,
) -> impl IntoView {
    let ready = RwSignal::new(false);
    // Effects do not run on the server.
    Effect::new(move |_| ready.set(true));
    let copied = RwSignal::new(false);
    let element = NodeRef::<leptos::html::Input>::new();
    #[cfg(feature = "hydrate")]
    let copy = {
        let value = value.clone();
        let reset = StoredValue::new(None::<TimeoutHandle>);
        move |_| {
            // Takes back the confirmation of an earlier click, so that screen readers announce the
            // next one and a refusal does not look like a success.
            if let Some(earlier) = reset.get_value() {
                earlier.clear();
            }
            copied.set(false);
            let value = value.clone();
            leptos::task::spawn_local(async move {
                if browser::copy(&value).await {
                    copied.set(true);
                    let handle = set_timeout_with_handle(move || copied.set(false), CONFIRMATION);
                    reset.set_value(handle.ok());
                } else if let Some(element) = element.get_untracked() {
                    let _ = element.focus();
                    element.select();
                }
            });
        }
    };
    #[cfg(not(feature = "hydrate"))]
    let copy = |_| {};

    let description = Description::new(&id, help, None);
    let label_id = format!("{id}-label");
    let described_by = label_id.clone();
    view! {
        <div class=FIELD>
            <label id=label_id for=id.clone() class=LABEL>
                {label}
            </label>
            <div class="flex gap-2">
                <input
                    node_ref=element
                    id=id
                    r#type="text"
                    readonly
                    value=value
                    aria-describedby=description.ids()
                    class=format!("min-w-0 px-3 font-mono {LINE} {CONTROL} {}", description.border())
                />
                // Keeps its place while it is invisible, so that the field does not jump.
                <span class:invisible=move || !ready.get()>
                    <IconButton
                        label=texts.copy
                        variant=ButtonVariant::Secondary
                        attr:aria-describedby=described_by
                        on:click=copy
                    >
                        {move || {
                            let name = if copied.get() { IconName::Check } else { IconName::Copy };
                            view! { <Icon name/> }
                        }}
                    </IconButton>
                </span>
            </div>
            <span role="status" class="sr-only">
                {move || copied.get().then(|| texts.copied.clone())}
            </span>
            {description.view()}
        </div>
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    /// Whether the text is in the clipboard now.
    pub(super) async fn copy(text: &str) -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        // Without HTTPS, except on localhost, the browser has no clipboard, and asking for it anyway
        // would end the island.
        if !window.is_secure_context() {
            return false;
        }
        window
            .navigator()
            .clipboard()
            .write_text(text)
            .await
            .is_ok()
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::components::tests::html;
    use crate::translations::Locale;

    fn field() -> String {
        html(|| {
            view! {
                <CopyField
                    id="link"
                    label="Invitation link"
                    value="https://ferrix.example/-/invitation/abc"
                    help="Works once."
                    texts=CopyFieldTexts::new(Locale::en)
                />
            }
        })
    }

    #[test]
    fn the_value_can_be_read_but_not_changed_or_sent() {
        let html = field();

        assert!(
            html.contains(
                r#"<input id="link" type="text" readonly value="https://ferrix.example/-/invitation/abc" aria-describedby="link-help""#
            ),
            "{html}"
        );
        assert!(!html.contains(" name="), "{html}");
        assert!(html.contains(r#"for="link""#), "{html}");
    }

    #[test]
    fn the_button_says_what_it_copies_and_is_invisible_until_the_island_runs() {
        let html = field();

        assert!(
            html.contains(r#"<span class="invisible"><button"#),
            "{html}"
        );
        assert!(html.contains(r#"aria-label="Copy""#), "{html}");
        assert!(html.contains(r#"aria-describedby="link-label""#), "{html}");
        assert!(html.contains(r#"id="link-label""#), "{html}");
        assert!(!html.contains("Copied</span>"), "{html}");
    }

    #[cfg(debug_assertions)]
    #[test]
    fn its_own_texts_are_translated() {
        let texts = CopyFieldTexts::new(Locale::en_XA);

        for text in [&texts.copy, &texts.copied] {
            assert!(text.starts_with('[') && text.ends_with(']'), "{text}");
        }
        assert_ne!(texts.copy, texts.copied);
    }
}
