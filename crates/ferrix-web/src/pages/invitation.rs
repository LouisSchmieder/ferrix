//! The page behind an invitation link, on which a person becomes a user. No other page links to it.
//!
//! The address contains the token. The pages therefore do not repeat it: the form has no `action`,
//! which sends it to the address of the page, and the breadcrumb has an empty link.

use axum::body::Body;
use axum::extract::rejection::PathRejection;
use axum::extract::{DefaultBodyLimit, Form, FromRequest, Path, State};
use axum::http::header::{CACHE_CONTROL, REFERRER_POLICY};
use axum::http::{HeaderValue, Request, StatusCode};
use axum::response::Response;
use axum::routing::get;
use axum::{Router, http::request::Parts};
use ferrix_accounts::{
    AcceptError, Accounts, DisplayNameProblem, EmailProblem, NewUser, PasswordProblem, Problems,
    User, UsernameProblem,
};
use leptos::prelude::*;
use serde::Deserialize;
use tower_http::set_header::SetResponseHeaderLayer;
use tracing::{error, warn};

use crate::components::{
    Button, ButtonVariant, Notice, NoticeVariant, TextField, TextFieldKind, TextFieldProps,
};
use crate::layout::{Crumb, Page};
use crate::translations::{Locale, i18n::*, request_locale};

/// Far more than the fields can hold, so that nobody makes the server read large forms.
const LARGEST_FORM: usize = 16 * 1024;

/// Serves the invitation with the token that follows the path of this router.
pub(crate) fn router(accounts: Accounts) -> Router {
    Router::new()
        .route("/{token}", get(show).post(accept))
        .layer(DefaultBodyLimit::max(LARGEST_FORM))
        // Other websites, and the caches between browser and server, must not learn the token.
        .layer(SetResponseHeaderLayer::overriding(
            REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .with_state(accounts)
}

/// The fields as the browser sends them. A missing one counts as empty.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Fields {
    username: String,
    display_name: String,
    email: String,
    password: String,
    password_repeated: String,
}

/// What the form shows, never a password.
#[derive(Clone, Default)]
struct FormState {
    username: String,
    display_name: String,
    email: String,
    problems: Problems,
    passwords_differ: bool,
    busy: bool,
}

/// What the page says.
#[derive(Clone)]
enum Content {
    Form(FormState),
    Accepted {
        username: String,
    },
    Invalid,
    /// The form could not be read, with the status that says why.
    Unreadable(StatusCode),
    Unavailable,
}

impl Content {
    fn status(&self) -> StatusCode {
        match self {
            Self::Form(form) if form.busy => StatusCode::SERVICE_UNAVAILABLE,
            Self::Form(form) if form.is_rejected() => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Form(_) | Self::Accepted { .. } => StatusCode::OK,
            Self::Invalid => StatusCode::NOT_FOUND,
            Self::Unreadable(status) => *status,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

impl FormState {
    fn is_rejected(&self) -> bool {
        self.passwords_differ || !self.problems.is_empty()
    }
}

type Token = Result<Path<String>, PathRejection>;

/// A token that is no text belongs to no invitation, like an empty one.
fn text(token: Token) -> String {
    token.map(|Path(token)| token).unwrap_or_default()
}

async fn show(State(accounts): State<Accounts>, token: Token, request: Request<Body>) -> Response {
    let (parts, _) = request.into_parts();
    let content = match accounts.is_invitation_open(&text(token)).await {
        Ok(true) => Content::Form(FormState::default()),
        Ok(false) => Content::Invalid,
        Err(error) => unavailable(&error),
    };
    render(parts, content).await
}

async fn accept(
    State(accounts): State<Accounts>,
    token: Token,
    request: Request<Body>,
) -> Response {
    let token = text(token);
    let (parts, body) = request.into_parts();
    // Before the form is read, so that everything sent without an invitation gets the same answer.
    let content = match accounts.is_invitation_open(&token).await {
        Ok(true) => {
            let form = Form::from_request(Request::from_parts(parts.clone(), body), &()).await;
            match form {
                Ok(Form(fields)) => submit(&accounts, &token, fields).await,
                Err(rejection) => Content::Unreadable(rejection.status()),
            }
        }
        Ok(false) => Content::Invalid,
        Err(error) => unavailable(&error),
    };
    render(parts, content).await
}

async fn submit(accounts: &Accounts, token: &str, fields: Fields) -> Content {
    let passwords_differ = fields.password != fields.password_repeated;
    let new_user = NewUser {
        username: fields.username,
        display_name: fields.display_name,
        email: fields.email,
        password: fields.password,
    };
    let result = if passwords_differ {
        // Shows the other problems at the same time.
        match accounts.problems(&new_user).await {
            Ok(problems) => Err(AcceptError::Rejected(problems)),
            Err(error) => Err(AcceptError::Database(error)),
        }
    } else {
        accounts.accept_invitation(token, &new_user).await
    };
    answer(result, new_user, passwords_differ)
}

/// What the page says after the form was sent.
fn answer(result: Result<User, AcceptError>, new_user: NewUser, passwords_differ: bool) -> Content {
    let (problems, busy) = match result {
        Ok(user) => {
            return Content::Accepted {
                username: user.username,
            };
        }
        Err(AcceptError::InvalidInvitation) => return Content::Invalid,
        Err(AcceptError::Rejected(problems)) => (problems, false),
        Err(error @ AcceptError::Busy) => {
            warn!(%error, "refused to create a user");
            (Problems::default(), true)
        }
        Err(error @ (AcceptError::Hash(_) | AcceptError::Database(_))) => {
            return unavailable(&error);
        }
    };
    Content::Form(FormState {
        username: new_user.username,
        display_name: new_user.display_name,
        email: new_user.email,
        problems,
        passwords_differ,
        busy,
    })
}

fn unavailable(error: &dyn std::error::Error) -> Content {
    error!(%error, "cannot answer a request for an invitation");
    Content::Unavailable
}

async fn render(parts: Parts, content: Content) -> Response {
    let status = content.status();
    let page = leptos_axum::render_app_to_stream(move || {
        view! { <InvitationPage content=content.clone()/> }
    });
    let mut response = page(Request::from_parts(parts, Body::empty())).await;
    *response.status_mut() = status;
    response
}

#[component]
fn InvitationPage(content: Content) -> impl IntoView {
    let locale = request_locale();
    let title = match &content {
        Content::Form(_) => td_string!(locale, invitation.title).to_string(),
        Content::Accepted { .. } => td_string!(locale, invitation.accepted_title).to_string(),
        Content::Invalid => td_string!(locale, invitation.invalid_title).to_string(),
        Content::Unreadable(_) => td_string!(locale, invitation.unreadable_title).to_string(),
        Content::Unavailable => td_string!(locale, invitation.unavailable_title).to_string(),
    };
    let breadcrumb = vec![Crumb {
        label: td_string!(locale, invitation.breadcrumb).to_string(),
        href: String::new(),
    }];
    let body = match content {
        Content::Form(form) => view! { <InvitationForm locale form/> }.into_any(),
        Content::Accepted { username } => {
            let text = td_string!(locale, invitation.accepted_text, username = username);
            view! { <p class="mt-2">{text}</p> }.into_any()
        }
        Content::Invalid => {
            view! { <p class="mt-2">{td!(locale, invitation.invalid_text)}</p> }.into_any()
        }
        Content::Unreadable(_) => {
            view! { <p class="mt-2">{td!(locale, invitation.unreadable_text)}</p> }.into_any()
        }
        Content::Unavailable => {
            view! { <p class="mt-2">{td!(locale, invitation.unavailable_text)}</p> }.into_any()
        }
    };
    view! {
        <Page locale title=title.clone() breadcrumb>
            <h1 class="mt-2 text-2xl font-semibold">{title}</h1>
            {body}
        </Page>
    }
}

#[component]
fn InvitationForm(locale: Locale, form: FormState) -> impl IntoView {
    let notice = if form.busy {
        Some(td_string!(locale, invitation.busy_text).to_string())
    } else if form.is_rejected() {
        Some(td_string!(locale, invitation.rejected_text).to_string())
    } else {
        None
    };
    let problems = form.problems;
    let password_repeated_error = form
        .passwords_differ
        .then(|| td_string!(locale, invitation.password_repeated_different).to_string());
    view! {
        {notice
            .map(|text| {
                let title = td_string!(locale, invitation.rejected_title).to_string();
                view! {
                    <div class="mt-4 max-w-sm">
                        <Notice variant=NoticeVariant::Error title>{text}</Notice>
                    </div>
                }
            })}
        <form method="post" class="mt-4 flex flex-col items-start gap-4">
            {TextField(TextFieldProps {
                id: "username".to_owned(),
                name: "username".to_owned(),
                label: td_string!(locale, invitation.username).to_string(),
                kind: TextFieldKind::Text,
                value: Some(form.username),
                help: Some(td_string!(locale, invitation.username_help).to_string()),
                error: problems.username.map(|problem| username_error(locale, problem)),
                autocomplete: Some("username"),
                disabled: false,
            })}
            {TextField(TextFieldProps {
                id: "display-name".to_owned(),
                name: "display_name".to_owned(),
                label: td_string!(locale, invitation.display_name).to_string(),
                kind: TextFieldKind::Text,
                value: Some(form.display_name),
                help: Some(td_string!(locale, invitation.display_name_help).to_string()),
                error: problems.display_name.map(|problem| display_name_error(locale, problem)),
                autocomplete: Some("name"),
                disabled: false,
            })}
            {TextField(TextFieldProps {
                id: "email".to_owned(),
                name: "email".to_owned(),
                label: td_string!(locale, invitation.email).to_string(),
                kind: TextFieldKind::Email,
                value: Some(form.email),
                help: None,
                error: problems.email.map(|problem| email_error(locale, problem)),
                autocomplete: Some("email"),
                disabled: false,
            })}
            {TextField(TextFieldProps {
                id: "password".to_owned(),
                name: "password".to_owned(),
                label: td_string!(locale, invitation.password).to_string(),
                kind: TextFieldKind::Password,
                value: None,
                help: Some(td_string!(locale, invitation.password_help).to_string()),
                error: problems.password.map(|problem| password_error(locale, problem)),
                autocomplete: Some("new-password"),
                disabled: false,
            })}
            {TextField(TextFieldProps {
                id: "password-repeated".to_owned(),
                name: "password_repeated".to_owned(),
                label: td_string!(locale, invitation.password_repeated).to_string(),
                kind: TextFieldKind::Password,
                value: None,
                help: None,
                error: password_repeated_error,
                autocomplete: Some("new-password"),
                disabled: false,
            })}
            <Button variant=ButtonVariant::Primary submit=true>
                {td!(locale, invitation.submit)}
            </Button>
        </form>
    }
}

fn username_error(locale: Locale, problem: UsernameProblem) -> String {
    match problem {
        UsernameProblem::Missing => td_string!(locale, invitation.username_missing),
        UsernameProblem::Invalid => td_string!(locale, invitation.username_invalid),
        UsernameProblem::Taken => td_string!(locale, invitation.username_taken),
    }
    .to_string()
}

fn display_name_error(locale: Locale, problem: DisplayNameProblem) -> String {
    match problem {
        DisplayNameProblem::Missing => td_string!(locale, invitation.display_name_missing),
        DisplayNameProblem::TooLong => td_string!(locale, invitation.display_name_too_long),
        DisplayNameProblem::Invalid => td_string!(locale, invitation.display_name_invalid),
    }
    .to_string()
}

fn email_error(locale: Locale, problem: EmailProblem) -> String {
    match problem {
        EmailProblem::Missing => td_string!(locale, invitation.email_missing),
        EmailProblem::Invalid => td_string!(locale, invitation.email_invalid),
        EmailProblem::Taken => td_string!(locale, invitation.email_taken),
    }
    .to_string()
}

fn password_error(locale: Locale, problem: PasswordProblem) -> String {
    match problem {
        PasswordProblem::Missing => td_string!(locale, invitation.password_missing),
        PasswordProblem::TooShort => td_string!(locale, invitation.password_too_short),
        PasswordProblem::TooLong => td_string!(locale, invitation.password_too_long),
        PasswordProblem::Common => td_string!(locale, invitation.password_common),
        PasswordProblem::ResemblesUsername => {
            td_string!(locale, invitation.password_resembles_username)
        }
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};

    use any_spawner::Executor;
    use axum::body::to_bytes;

    use super::*;

    /// Collects the log of the current thread, on which the test runs.
    #[derive(Clone, Default)]
    struct Log(Arc<Mutex<Vec<u8>>>);

    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("the log").write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_busy_server_asks_to_try_again_and_keeps_everything_but_the_password() {
        let _ = Executor::init_tokio();
        let new_user = NewUser {
            username: "ada".to_owned(),
            display_name: "Ada Lovelace".to_owned(),
            email: "ada@example.com".to_owned(),
            password: "correct horse battery".to_owned(),
        };

        let log = Log::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .with_writer(move || writer.clone())
            .finish();

        let content = tracing::subscriber::with_default(subscriber, || {
            answer(Err(AcceptError::Busy), new_user, false)
        });
        let (parts, ()) = Request::new(()).into_parts();
        let response = render(parts, content).await;

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("a page");
        let page = String::from_utf8(body.to_vec()).expect("UTF-8");
        assert!(page.contains("Ferrix is busy at the moment."), "{page}");
        for value in ["ada", "Ada Lovelace", "ada@example.com"] {
            assert!(page.contains(&format!("value=\"{value}\"")), "{page}");
        }
        assert!(!page.contains("correct horse battery"), "{page}");
        let log = String::from_utf8(log.0.lock().expect("the log").clone()).expect("UTF-8");
        assert!(log.contains("\"level\":\"WARN\""), "{log}");
        assert!(log.contains("too many passwords are being hashed"), "{log}");
    }
}
