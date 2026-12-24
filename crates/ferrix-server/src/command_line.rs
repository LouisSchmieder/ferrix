//! The commands of `ferrix`. Their texts are English only.

use std::io::{self, Write};
use std::time::Duration;

use clap::{Args, Parser, Subcommand};
use ferrix_accounts::{Accounts, Validity};

use crate::ServerError;
use crate::public_url::PublicUrl;

/// The Ferrix server. Without a command, it starts.
#[derive(Debug, Parser)]
#[command(name = "ferrix", version)]
pub(crate) struct CommandLine {
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Manage instance admins
    #[command(subcommand)]
    Admin(AdminCommand),
}

#[derive(Debug, Subcommand)]
pub(crate) enum AdminCommand {
    /// Print a link with which one person becomes an instance admin
    Invite(Invite),
}

#[derive(Debug, Args)]
pub(crate) struct Invite {
    /// How long the link works: a number with s, m, h, d or w, such as 12h or 7d, or never
    #[arg(long, value_name = "DURATION", default_value = "7d", value_parser = valid_for)]
    valid_for: ValidFor,
}

/// A validity as it was typed, for the message.
#[derive(Debug, Clone)]
struct ValidFor {
    typed: String,
    validity: Validity,
}

fn valid_for(typed: &str) -> Result<ValidFor, String> {
    let validity = if typed == "never" {
        Validity::Unlimited
    } else {
        let time = duration(typed).ok_or(
            "use a whole number with s, m, h, d or w for the unit, such as 12h or 7d, or never",
        )?;
        Validity::lasting(time).map_err(|error| error.to_string())?
    };
    Ok(ValidFor {
        typed: typed.to_owned(),
        validity,
    })
}

/// A whole number and the first letter of its unit, from seconds to weeks.
fn duration(typed: &str) -> Option<Duration> {
    let number = typed.trim_end_matches(|character: char| !character.is_ascii_digit());
    let unit = match typed.strip_prefix(number)? {
        "s" => 1,
        "m" => 60,
        "h" => 60 * 60,
        "d" => 24 * 60 * 60,
        "w" => 7 * 24 * 60 * 60,
        _ => return None,
    };
    if !number.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    let number: u64 = number.parse().ok()?;
    number.checked_mul(unit).map(Duration::from_secs)
}

/// Writes the link to standard output and everything else to standard error, so that a script can
/// use the link.
pub(crate) async fn invite(
    invite: &Invite,
    accounts: &Accounts,
    public_url: &PublicUrl,
) -> Result<(), ServerError> {
    let ValidFor { typed, validity } = &invite.valid_for;
    let token = accounts.create_invitation(true, *validity).await?;

    let mut messages = io::stderr();
    if validity.is_unsafe() {
        // The link matters more than a message that nobody can read.
        let _ = writeln!(
            messages,
            "Warning: a link that works for more than 7 days may be unsafe. Whoever finds it can become an instance admin."
        );
    }
    let end = match validity {
        Validity::Unlimited => "never expires".to_owned(),
        Validity::Limited(_) => format!("expires after {typed}"),
    };
    let _ = writeln!(
        messages,
        "Whoever opens this link first can become an instance admin. It works once, {end} and is not shown again:"
    );
    let path = format!("{}/{}", ferrix_web::INVITATION_PATH, token.as_str());
    writeln!(io::stdout(), "{}", public_url.with_path(&path)).map_err(ServerError::Output)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use clap::CommandFactory;

    use super::{CommandLine, duration};

    #[test]
    fn a_duration_is_a_number_with_a_unit() {
        for (typed, seconds) in [
            ("45s", 45),
            ("90m", 5_400),
            ("12h", 43_200),
            ("7d", 604_800),
            ("2w", 1_209_600),
        ] {
            assert_eq!(
                duration(typed),
                Some(Duration::from_secs(seconds)),
                "{typed}"
            );
        }
        for typed in [
            "",
            "7",
            "d",
            "7y",
            "7D",
            "-1d",
            "+7d",
            "1.5h",
            "1d12h",
            "7 d",
            "99999999999999999d",
        ] {
            assert_eq!(duration(typed), None, "{typed}");
        }
    }

    #[test]
    fn the_commands_are_consistent() {
        CommandLine::command().debug_assert();
    }
}
