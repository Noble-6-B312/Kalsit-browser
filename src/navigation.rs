use std::fmt;
use url::Url;

/// Errors returned when an address-bar value cannot be navigated safely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    Invalid,
    UnsupportedScheme,
    EmbeddedCredentials,
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("Enter a website address."),
            Self::Invalid => f.write_str("This address is not valid."),
            Self::UnsupportedScheme => {
                f.write_str("Only HTTP, HTTPS, and about:blank addresses are supported.")
            }
            Self::EmbeddedCredentials => {
                f.write_str("Addresses containing embedded usernames or passwords are blocked.")
            }
        }
    }
}

impl std::error::Error for AddressError {}

/// Normalize an address-bar value without performing a search or network request.
///
/// Bare hostnames are treated as HTTPS. Only HTTP(S) and about:blank are accepted;
/// other schemes are deliberately rejected rather than passed to WebKit.
pub fn normalize_address(input: &str) -> Result<Url, AddressError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(AddressError::Empty);
    }

    let candidate = if input.contains("://") || input.starts_with("about:") {
        input.to_owned()
    } else {
        format!("https://{input}")
    };

    let url = Url::parse(&candidate).map_err(|_| AddressError::Invalid)?;

    match url.scheme() {
        "http" | "https" => {
            if url.host_str().is_none() {
                return Err(AddressError::Invalid);
            }
            if !url.username().is_empty() || url.password().is_some() {
                return Err(AddressError::EmbeddedCredentials);
            }
            Ok(url)
        }
        "about" if url.as_str() == "about:blank" => Ok(url),
        _ => Err(AddressError::UnsupportedScheme),
    }
}

#[cfg(test)]
mod tests {
    use super::{AddressError, normalize_address};

    #[test]
    fn adds_https_to_bare_hostnames() {
        assert_eq!(
            normalize_address("example.com/path").unwrap().as_str(),
            "https://example.com/path"
        );
    }

    #[test]
    fn preserves_explicit_http_and_https() {
        assert_eq!(
            normalize_address("http://localhost:8080").unwrap().scheme(),
            "http"
        );
        assert_eq!(
            normalize_address("https://example.com").unwrap().scheme(),
            "https"
        );
    }

    #[test]
    fn permits_only_about_blank() {
        assert_eq!(
            normalize_address("about:blank").unwrap().as_str(),
            "about:blank"
        );
        assert_eq!(
            normalize_address("about:config"),
            Err(AddressError::UnsupportedScheme)
        );
    }

    #[test]
    fn rejects_unsupported_schemes() {
        assert_eq!(
            normalize_address("ftp://example.com"),
            Err(AddressError::UnsupportedScheme)
        );
    }

    #[test]
    fn rejects_embedded_credentials() {
        assert_eq!(
            normalize_address("https://user:password@example.com"),
            Err(AddressError::EmbeddedCredentials)
        );
    }

    #[test]
    fn rejects_empty_and_malformed_values() {
        assert_eq!(normalize_address("   "), Err(AddressError::Empty));
        assert_eq!(normalize_address("https://"), Err(AddressError::Invalid));
    }
}
