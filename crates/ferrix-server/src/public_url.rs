//! The address under which browsers reach the instance.

use std::str::FromStr;

use url::{Host, Url};

/// `https`, or `http` for the own machine, without a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PublicUrl(Url);

/// Why an address cannot be the public URL. No message quotes it, because it may contain a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum PublicUrlError {
    #[error("is not a URL such as https://ferrix.example.com")]
    Invalid,
    #[error("must start with https://; http:// is possible only for localhost")]
    Insecure,
    #[error(
        "must contain nothing after the host and port, and no username or password, such as https://ferrix.example.com"
    )]
    MoreThanHost,
}

impl FromStr for PublicUrl {
    type Err = PublicUrlError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(text).map_err(|_| PublicUrlError::Invalid)?;
        let local = match url.host() {
            Some(Host::Domain(domain)) => domain == "localhost",
            Some(Host::Ipv4(address)) => address.is_loopback(),
            Some(Host::Ipv6(address)) => address.is_loopback(),
            None => return Err(PublicUrlError::Invalid),
        };
        match url.scheme() {
            "https" => {}
            "http" if local => {}
            "http" => return Err(PublicUrlError::Insecure),
            _ => return Err(PublicUrlError::Invalid),
        }
        let only_host = url.path() == "/"
            && url.query().is_none()
            && url.fragment().is_none()
            && url.username().is_empty()
            && url.password().is_none();
        if !only_host {
            return Err(PublicUrlError::MoreThanHost);
        }
        Ok(Self(url))
    }
}

impl PublicUrl {
    /// The address of a page. `path` starts with a slash.
    pub(crate) fn with_path(&self, path: &str) -> String {
        format!("{}{path}", self.0.as_str().trim_end_matches('/'))
    }
}

#[cfg(test)]
mod tests {
    use super::{PublicUrl, PublicUrlError};

    #[test]
    fn https_is_possible_for_every_host_and_http_only_for_the_own_machine() {
        for url in [
            "https://ferrix.example.com",
            "https://ferrix.example.com:8443/",
            "https://192.0.2.1",
            "http://localhost:3000",
            "http://LOCALHOST",
            "http://127.0.0.1:3000",
            "http://127.1.2.3",
            "http://[::1]:3000",
        ] {
            assert!(url.parse::<PublicUrl>().is_ok(), "{url}");
        }
        for url in [
            "http://ferrix.example.com",
            "http://localhost.example.com",
            "http://192.168.1.10:3000",
            "http://0.0.0.0:3000",
            "http://[2001:db8::1]",
        ] {
            assert_eq!(
                url.parse::<PublicUrl>(),
                Err(PublicUrlError::Insecure),
                "{url}"
            );
        }
    }

    #[test]
    fn anything_but_scheme_host_and_port_is_refused() {
        for url in [
            "",
            "ferrix.example.com",
            "localhost:3000",
            "ftp://localhost",
            "https://",
        ] {
            assert_eq!(
                url.parse::<PublicUrl>(),
                Err(PublicUrlError::Invalid),
                "{url}"
            );
        }
        for url in [
            "https://example.com/ferrix",
            "https://example.com/?a",
            "https://example.com/#a",
            "https://ada@example.com",
            "https://:secret@example.com",
        ] {
            assert_eq!(
                url.parse::<PublicUrl>(),
                Err(PublicUrlError::MoreThanHost),
                "{url}"
            );
        }
    }

    #[test]
    fn a_path_follows_the_host_after_one_slash() {
        for url in ["https://example.com:8443", "https://example.com:8443/"] {
            let url: PublicUrl = url.parse().expect("a public URL");
            assert_eq!(
                url.with_path("/-/health"),
                "https://example.com:8443/-/health"
            );
        }
    }
}
