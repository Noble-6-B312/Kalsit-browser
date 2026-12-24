//! Navigation-time classification against the locally verified Primary list.
//!
//! This module is deliberately a pure decision layer: it performs no network,
//! filesystem, GTK, or user-interface work. Exact-host matching is intentional;
//! subdomain inheritance is not enabled without a Public Suffix List policy.

use url::Url;

use crate::threat_list::ThreatList;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreatDecision {
    /// The URI is not an ordinary HTTP(S) web navigation.
    Skipped,
    /// No exact hostname match exists in the loaded list.
    NoMatch,
    /// The exact hostname is present in the loaded list.
    Match { hostname: String },
}

/// Classify a web URI using an already verified local threat list.
///
/// Only HTTP and HTTPS are evaluated. Other schemes, malformed URLs, and
/// URLs containing embedded credentials are skipped rather than treated as
/// clean. The caller must separately handle the absence or staleness of a
/// cache; this function never interprets missing data as a clean result.
pub fn classify_uri(uri: &str, list: &ThreatList) -> ThreatDecision {
    let Ok(parsed) = Url::parse(uri) else {
        return ThreatDecision::Skipped;
    };

    if !matches!(parsed.scheme(), "http" | "https")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return ThreatDecision::Skipped;
    }

    let Some(hostname) = parsed.host_str() else {
        return ThreatDecision::Skipped;
    };

    if list.contains_exact_host(hostname) {
        ThreatDecision::Match {
            hostname: hostname.to_ascii_lowercase(),
        }
    } else {
        ThreatDecision::NoMatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> ThreatList {
        crate::threat_list::parse_primary_feed(
            br#"{"list":"primary","count":2,"updated_at":"2026-12-24T00:00:00Z","domains":["phishing-example.invalid","xn--bcher-kva.example"]}"#
        ).expect("fixture parses")
    }

    #[test]
    fn detects_exact_http_and_https_hosts() {
        let list = list();
        assert_eq!(
            classify_uri("https://phishing-example.invalid/login?next=home", &list),
            ThreatDecision::Match {
                hostname: "phishing-example.invalid".to_string()
            }
        );
        assert_eq!(
            classify_uri("http://phishing-example.invalid:8080/", &list),
            ThreatDecision::Match {
                hostname: "phishing-example.invalid".to_string()
            }
        );
    }

    #[test]
    fn does_not_inherit_matches_to_subdomains_or_suffix_lookalikes() {
        let list = list();
        assert_eq!(
            classify_uri("https://sub.phishing-example.invalid/", &list),
            ThreatDecision::NoMatch
        );
        assert_eq!(
            classify_uri("https://notphishing-example.invalid/", &list),
            ThreatDecision::NoMatch
        );
    }

    #[test]
    fn normalizes_idn_hosts_before_matching() {
        let list = list();
        assert!(matches!(
            classify_uri("https://bücher.example/", &list),
            ThreatDecision::Match { .. }
        ));
    }

    #[test]
    fn skips_non_web_schemes_and_credentials() {
        let list = list();
        for uri in [
            "about:blank",
            "mailto:user@example.com",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://user:secret@phishing-example.invalid/",
        ] {
            assert_eq!(classify_uri(uri, &list), ThreatDecision::Skipped, "{uri}");
        }
    }

    #[test]
    fn malformed_urls_are_not_reported_as_clean() {
        assert_eq!(classify_uri("https://", &list()), ThreatDecision::Skipped);
    }
}
