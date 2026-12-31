use std::fmt;
use url::Url;

const QUERY_PLACEHOLDER: &str = "CALDRIS_QUERY_PLACEHOLDER_7F3A";

/// A search provider whose template has one %s query-value placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchProvider {
    pub id: String,
    pub name: String,
    pub template: String,
}

impl SearchProvider {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        template: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            template: template.into(),
        }
    }

    pub fn duckduckgo() -> Self {
        Self::new("duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q=%s")
    }

    /// Search engines offered directly by the browser.
    pub fn built_in_providers() -> Vec<Self> {
        vec![
            Self::duckduckgo(),
            Self::new("google", "Google", "https://www.google.com/search?q=%s"),
            Self::new("bing", "Bing", "https://www.bing.com/search?q=%s"),
        ]
    }

    pub fn build_search_url(&self, query: &str) -> Result<Url, AddressError> {
        if self.id.trim().is_empty()
            || self.name.trim().is_empty()
            || self.template.matches("%s").count() != 1
        {
            return Err(AddressError::InvalidSearchProvider);
        }
        let expanded = self.template.replace("%s", QUERY_PLACEHOLDER);
        let mut url = Url::parse(&expanded).map_err(|_| AddressError::InvalidSearchProvider)?;
        if url.scheme() != "https"
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(AddressError::InvalidSearchProvider);
        }
        let pairs: Vec<(String, String)> = url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
        if pairs
            .iter()
            .filter(|(_, value)| value == QUERY_PLACEHOLDER)
            .count()
            != 1
        {
            return Err(AddressError::InvalidSearchProvider);
        }
        url.set_query(None);
        {
            let mut query_pairs = url.query_pairs_mut();
            for (key, value) in pairs {
                query_pairs.append_pair(
                    &key,
                    if value == QUERY_PLACEHOLDER {
                        query
                    } else {
                        &value
                    },
                );
            }
        }
        Ok(url)
    }
}
/// The destination selected from the address bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationTarget {
    Url(Url),
    Search(Url),
}

/// A narrowly allowlisted request to hand a URI to a desktop application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalProtocol {
    Email,
    Telephone,
    Messaging,
    Discord,
    Steam,
}

impl ExternalProtocol {
    pub fn label(self) -> &'static str {
        match self {
            Self::Email => "correo electrónico",
            Self::Telephone => "teléfono",
            Self::Messaging => "mensajería",
            Self::Discord => "Discord",
            Self::Steam => "Steam",
        }
    }
}

/// Classify URI schemes that may be handed to a desktop application.
///
/// This does not launch anything. The caller must require a user gesture and
/// explicit confirmation before invoking the system URI handler.
pub fn external_protocol(uri: &str) -> Option<ExternalProtocol> {
    if uri.len() > 8192 || uri.trim() != uri {
        return None;
    }
    let parsed = Url::parse(uri).ok()?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return None;
    }
    if parsed.path().is_empty() && parsed.host_str().is_none() {
        return None;
    }

    match parsed.scheme() {
        "mailto" => Some(ExternalProtocol::Email),
        "tel" => Some(ExternalProtocol::Telephone),
        "sms" => Some(ExternalProtocol::Messaging),
        "discord" => Some(ExternalProtocol::Discord),
        "steam" => Some(ExternalProtocol::Steam),
        _ => None,
    }
}

/// Errors returned when an address-bar value cannot be navigated safely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    Invalid,
    UnsupportedScheme,
    EmbeddedCredentials,
    InvalidSearchProvider,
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
            Self::InvalidSearchProvider => {
                f.write_str("The search provider configuration is not valid.")
            }
        }
    }
}

impl std::error::Error for AddressError {}

/// Test helper for the initial DuckDuckGo provider.
#[cfg(test)]
pub fn resolve_input(input: &str) -> Result<NavigationTarget, AddressError> {
    resolve_input_with_provider(input, &SearchProvider::duckduckgo())
}

/// Classify address-bar input independently from search-provider selection.
pub fn resolve_input_with_provider(
    input: &str,
    provider: &SearchProvider,
) -> Result<NavigationTarget, AddressError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(AddressError::Empty);
    }
    if input == "about:blank" || input.contains("://") {
        return normalize_address(input).map(NavigationTarget::Url);
    }
    if input.chars().any(char::is_whitespace) {
        return provider
            .build_search_url(input)
            .map(NavigationTarget::Search);
    }
    if let Some((prefix, suffix)) = input.split_once(':') {
        let is_host_port = !prefix.is_empty()
            && suffix.chars().next().is_some_and(|ch| ch.is_ascii_digit())
            && prefix
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-');
        if !is_host_port && prefix.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return Err(AddressError::UnsupportedScheme);
        }
    }
    let candidate = format!("https://{input}");
    let parsed = Url::parse(&candidate).map_err(|_| AddressError::Invalid)?;
    let host = parsed.host_str().ok_or(AddressError::Invalid)?;
    let is_ip = host.parse::<std::net::IpAddr>().is_ok();
    let looks_like_host = is_ip || host.eq_ignore_ascii_case("localhost") || host.contains('.');
    if looks_like_host {
        normalize_address(&candidate).map(NavigationTarget::Url)
    } else {
        provider
            .build_search_url(input)
            .map(NavigationTarget::Search)
    }
}
/// Validate a URI delivered by the desktop environment.
///
/// Unlike address-bar input, external requests are never treated as search
/// terms and are not allowed to use the browser's internal about:blank page.
pub fn parse_external_uri(input: &str) -> Result<Url, AddressError> {
    if input.is_empty() || input.trim() != input {
        return Err(AddressError::Invalid);
    }

    let url = Url::parse(input).map_err(|_| AddressError::Invalid)?;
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
        _ => Err(AddressError::UnsupportedScheme),
    }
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
    use super::{
        AddressError, NavigationTarget, SearchProvider, normalize_address, parse_external_uri,
        resolve_input, resolve_input_with_provider,
    };

    #[test]
    fn external_protocols_are_narrowly_allowlisted() {
        use super::{ExternalProtocol, external_protocol};

        assert_eq!(
            external_protocol("mailto:user@example.com"),
            Some(ExternalProtocol::Email)
        );
        assert_eq!(
            external_protocol("tel:+15551234567"),
            Some(ExternalProtocol::Telephone)
        );
        assert_eq!(
            external_protocol("sms:+15551234567"),
            Some(ExternalProtocol::Messaging)
        );
        assert_eq!(
            external_protocol("discord://-/channels/123"),
            Some(ExternalProtocol::Discord)
        );
        assert_eq!(
            external_protocol("steam://openurl/https://example.com"),
            Some(ExternalProtocol::Steam)
        );
    }

    #[test]
    fn external_protocols_reject_unknown_or_malformed_uris() {
        use super::external_protocol;

        for uri in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "custom-app://launch",
            "https://user:secret@example.com",
            "mailto:",
            " tel:+15551234567",
        ] {
            assert_eq!(external_protocol(uri), None, "accepted {uri:?}");
        }
        assert_eq!(external_protocol(&"x".repeat(8193)), None);
    }

    #[test]
    fn external_uri_accepts_only_absolute_http_and_https_urls() {
        assert_eq!(
            parse_external_uri("https://example.com/path?code=secret")
                .unwrap()
                .as_str(),
            "https://example.com/path?code=secret"
        );
        assert_eq!(
            parse_external_uri("http://localhost:4312/callback")
                .unwrap()
                .scheme(),
            "http"
        );
    }

    #[test]
    fn external_uri_rejects_custom_schemes_without_search_fallback() {
        for uri in [
            "discord://-/channels/123",
            "steam://openurl/https://example.com",
            "file:///tmp/test",
        ] {
            assert_eq!(
                parse_external_uri(uri),
                Err(AddressError::UnsupportedScheme)
            );
        }
    }

    #[test]
    fn external_uri_rejects_credentials_and_malformed_values() {
        assert_eq!(
            parse_external_uri("https://user:password@example.com"),
            Err(AddressError::EmbeddedCredentials)
        );
        for uri in [
            "",
            " https://example.com",
            "https://example.com ",
            "https://",
            "not a URL",
        ] {
            assert!(parse_external_uri(uri).is_err(), "accepted {uri:?}");
        }
    }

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
        assert!(matches!(
            resolve_input("example.com/path"),
            Ok(NavigationTarget::Url(_))
        ));
        assert!(matches!(
            resolve_input("localhost:8080"),
            Ok(NavigationTarget::Url(_))
        ));
        assert!(matches!(
            resolve_input("192.168.1.10"),
            Ok(NavigationTarget::Url(_))
        ));
    }

    #[test]
    fn resolves_words_and_phrases_as_searches() {
        let target = resolve_input("weather").unwrap();
        let NavigationTarget::Search(url) = target else {
            panic!("expected a search target");
        };
        assert_eq!(
            url.query_pairs().find(|(key, _)| key == "q").unwrap().1,
            "weather"
        );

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
        assert_eq!(
            url.query_pairs().find(|(key, _)| key == "q").unwrap().1,
            "cats & dogs"
        );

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
    fn custom_provider_encodes_search_terms_and_preserves_other_parameters() {
        let provider = SearchProvider::new(
            "google",
            "Google",
            "https://www.google.com/search?q=%s&source=caldris",
        );
        let NavigationTarget::Search(url) =
            resolve_input_with_provider("cats & dogs + tea", &provider).unwrap()
        else {
            panic!("expected search");
        };
        let pairs: Vec<_> = url.query_pairs().collect();
        assert!(pairs.contains(&("q".into(), "cats & dogs + tea".into())));
        assert!(pairs.contains(&("source".into(), "caldris".into())));
    }

    #[test]
    fn built_in_provider_catalogue_contains_validated_https_endpoints() {
        let providers = SearchProvider::built_in_providers();
        assert_eq!(
            providers
                .iter()
                .map(|provider| provider.id.as_str())
                .collect::<Vec<_>>(),
            vec!["duckduckgo", "google", "bing"]
        );
        for provider in providers {
            assert!(provider.build_search_url("caldris test").is_ok());
        }
    }

    #[test]
    fn invalid_search_provider_templates_are_rejected() {
        for template in [
            "http://search.example/?q=%s",
            "https://user:pass@search.example/?q=%s",
            "https://search.example/?q=%s&x=%s",
            "https://search.example/path/%s",
            "not a URL %s",
        ] {
            let provider = SearchProvider::new("custom", "Custom", template);
            assert_eq!(
                provider.build_search_url("test"),
                Err(AddressError::InvalidSearchProvider)
            );
        }
    }

    #[test]
    fn custom_provider_does_not_intercept_web_addresses() {
        let provider = SearchProvider::new("custom", "Custom", "https://search.example/?q=%s");
        let target = resolve_input_with_provider("https://example.com/path", &provider).unwrap();
        assert!(matches!(target, NavigationTarget::Url(_)));
    }

    #[test]
    fn rejects_unsupported_schemes_instead_of_searching_them() {
        assert_eq!(
            resolve_input("ftp://example.com"),
            Err(AddressError::UnsupportedScheme)
        );
        assert_eq!(
            resolve_input("javascript:alert(1)"),
            Err(AddressError::UnsupportedScheme)
        );
        assert_eq!(
            resolve_input("about:config"),
            Err(AddressError::UnsupportedScheme)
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
        assert_eq!(resolve_input("   "), Err(AddressError::Empty));
    }
}
