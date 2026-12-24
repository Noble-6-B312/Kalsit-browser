use std::fmt;
use url::Url;

/// The destination selected from the address bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationTarget {
    Url(Url),
    Search(Url),
}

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
            Self::Empty => f.write_str("Enter a website address or search term."),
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

/// Resolve address-bar input to either a web address or a DuckDuckGo search.
///
/// Explicit schemes are never silently converted into searches: unsupported
/// schemes remain errors. Bare dotted hosts, localhost, and IP addresses are
/// treated as HTTPS addresses; ordinary words and phrases become searches.
pub fn resolve_input(input: &str) -> Result<NavigationTarget, AddressError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(AddressError::Empty);
    }

    if input == "about:blank" {
        return normalize_address(input).map(NavigationTarget::Url);
    }

    if input.contains("://") {
        return normalize_address(input).map(NavigationTarget::Url);
    }

    // Whitespace makes this a search phrase, even when it contains punctuation
    // such as a colon ("site: example.com", for instance).
    if input.chars().any(char::is_whitespace) {
        return build_search_url(input).map(NavigationTarget::Search);
    }

    // A colon followed by a non-numeric suffix is likely an explicit scheme
    // (for example, javascript: or ftp:), not a hostname and port.
    if let Some((prefix, suffix)) = input.split_once(':') {
        let is_host_port = !prefix.is_empty()
            && suffix.chars().next().is_some_and(|ch| ch.is_ascii_digit())
            && prefix.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-');
        if !is_host_port && prefix.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return Err(AddressError::UnsupportedScheme);
        }
    }

    let candidate = format!("https://{input}");
    let parsed = Url::parse(&candidate).map_err(|_| AddressError::Invalid)?;
    let host = parsed.host_str().ok_or(AddressError::Invalid)?;
    let is_ip = host.parse::<std::net::IpAddr>().is_ok();
    let looks_like_host = is_ip
        || host.eq_ignore_ascii_case("localhost")
        || host.contains('.');

    if looks_like_host {
        normalize_address(&candidate).map(NavigationTarget::Url)
    } else {
        build_search_url(input).map(NavigationTarget::Search)
    }
}

/// Build a search URL using structured query encoding, never string concatenation.
fn build_search_url(query: &str) -> Result<Url, AddressError> {
    let mut url = Url::parse("https://duckduckgo.com/").map_err(|_| AddressError::Invalid)?;
    url.query_pairs_mut().append_pair("q", query);
    Ok(url)
}

/// Normalize a web address without performing a network request.
///
/// Bare hostnames are treated as HTTPS. Only HTTP(S) and about:blank are
/// accepted; other schemes and embedded credentials are rejected.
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
    use super::{AddressError, NavigationTarget, normalize_address, resolve_input};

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
    fn resolves_domains_localhost_and_ip_addresses_as_urls() {
        assert!(matches!(resolve_input("example.com/path"), Ok(NavigationTarget::Url(_))));
        assert!(matches!(resolve_input("localhost:8080"), Ok(NavigationTarget::Url(_))));
        assert!(matches!(resolve_input("192.168.1.10"), Ok(NavigationTarget::Url(_))));
    }

    #[test]
    fn resolves_words_and_phrases_as_searches() {
        let target = resolve_input("weather").unwrap();
        let NavigationTarget::Search(url) = target else {
            panic!("expected a search target");
        };
        assert_eq!(url.query_pairs().find(|(key, _)| key == "q").unwrap().1, "weather");

        let target = resolve_input("rust browser project").unwrap();
        let NavigationTarget::Search(url) = target else {
            panic!("expected a search target");
        };
        assert_eq!(
            url.query_pairs().find(|(key, _)| key == "q").unwrap().1,
            "rust browser project"
        );
    }

    #[test]
    fn search_terms_are_encoded_as_query_parameters() {
        let target = resolve_input("cats & dogs").unwrap();
        let NavigationTarget::Search(url) = target else {
            panic!("expected a search target");
        };
        assert_eq!(url.query_pairs().find(|(key, _)| key == "q").unwrap().1, "cats & dogs");

        let target = resolve_input("site: example.com").unwrap();
        let NavigationTarget::Search(url) = target else {
            panic!("expected a search target");
        };
        assert_eq!(
            url.query_pairs().find(|(key, _)| key == "q").unwrap().1,
            "site: example.com"
        );
    }

    #[test]
    fn rejects_unsupported_schemes_instead_of_searching_them() {
        assert_eq!(resolve_input("ftp://example.com"), Err(AddressError::UnsupportedScheme));
        assert_eq!(resolve_input("javascript:alert(1)"), Err(AddressError::UnsupportedScheme));
        assert_eq!(resolve_input("about:config"), Err(AddressError::UnsupportedScheme));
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
        assert_eq!(resolve_input("   "), Err(AddressError::Empty));
    }
}
