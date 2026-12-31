//! Pure, origin-scoped preferences for the per-site protection center.
//!
//! This module stores user intent only. It does not claim that a protection
//! engine exists or is active; callers must check engine availability separately.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use rhovian_browser::permissions::{OriginError, OriginKey};

pub const SITE_PROTECTION_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_PROTECTION_ENABLED: bool = true;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Protection {
    DangerousSites,
    Trackers,
    Ads,
    ThirdPartyCookies,
    Fingerprinting,
    Scripts,
    HttpsUpgrade,
}

impl Protection {
    pub const ALL: [Self; 7] = [
        Self::DangerousSites,
        Self::Trackers,
        Self::Ads,
        Self::ThirdPartyCookies,
        Self::Fingerprinting,
        Self::Scripts,
        Self::HttpsUpgrade,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteProtectionOverride {
    /// Canonical HTTP(S) origin, never a registrable-domain wildcard.
    pub origin: String,
    pub values: BTreeMap<Protection, bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteProtectionDocument {
    pub schema_version: u32,
    /// Missing entries inherit DEFAULT_PROTECTION_ENABLED.
    pub global: BTreeMap<Protection, bool>,
    /// Each entry applies to one exact scheme/host/port origin only.
    pub sites: Vec<SiteProtectionOverride>,
}

impl Default for SiteProtectionDocument {
    fn default() -> Self {
        Self {
            schema_version: SITE_PROTECTION_SCHEMA_VERSION,
            global: BTreeMap::new(),
            sites: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteProtectionDocumentError {
    UnsupportedVersion,
    InvalidOrigin(OriginError),
    DuplicateOrigin,
}

impl SiteProtectionDocument {
    pub fn validate(&self) -> Result<(), SiteProtectionDocumentError> {
        if self.schema_version != SITE_PROTECTION_SCHEMA_VERSION {
            return Err(SiteProtectionDocumentError::UnsupportedVersion);
        }
        let mut seen = BTreeSet::new();
        for site in &self.sites {
            let origin = OriginKey::parse_canonical(&site.origin)
                .map_err(SiteProtectionDocumentError::InvalidOrigin)?;
            if !seen.insert(origin) {
                return Err(SiteProtectionDocumentError::DuplicateOrigin);
            }
        }
        Ok(())
    }

    pub fn global_value(&self, protection: Protection) -> bool {
        self.global
            .get(&protection)
            .copied()
            .unwrap_or(DEFAULT_PROTECTION_ENABLED)
    }

    pub fn effective_value(&self, origin: &OriginKey, protection: Protection) -> bool {
        self.sites
            .iter()
            .find(|site| site.origin == origin.as_str())
            .and_then(|site| site.values.get(&protection).copied())
            .unwrap_or_else(|| self.global_value(protection))
    }

    pub fn set_global(&mut self, protection: Protection, enabled: bool) {
        if enabled == DEFAULT_PROTECTION_ENABLED {
            self.global.remove(&protection);
        } else {
            self.global.insert(protection, enabled);
        }
    }

    pub fn set_site(&mut self, origin: OriginKey, protection: Protection, enabled: bool) {
        let inherited_value = self.global_value(protection);
        let site = match self
            .sites
            .iter_mut()
            .find(|site| site.origin == origin.as_str())
        {
            Some(site) => site,
            None => {
                self.sites.push(SiteProtectionOverride {
                    origin: origin.as_str().to_string(),
                    values: BTreeMap::new(),
                });
                self.sites
                    .last_mut()
                    .expect("site override was just inserted")
            }
        };
        if enabled == inherited_value {
            site.values.remove(&protection);
        } else {
            site.values.insert(protection, enabled);
        }
        if site.values.is_empty() {
            self.sites.retain(|entry| entry.origin != origin.as_str());
        }
        self.sites.sort_by(|a, b| a.origin.cmp(&b.origin));
    }

    pub fn reset_site(&mut self, origin: &OriginKey) {
        self.sites.retain(|site| site.origin != origin.as_str());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin(value: &str) -> OriginKey {
        OriginKey::from_url(value).expect("valid test origin")
    }

    #[test]
    fn defaults_are_explicitly_privacy_oriented_but_are_only_preferences() {
        let document = SiteProtectionDocument::default();
        for protection in Protection::ALL {
            assert!(document.global_value(protection));
        }
        assert!(document.sites.is_empty());
    }

    #[test]
    fn site_override_wins_over_global_and_can_be_reset() {
        let mut document = SiteProtectionDocument::default();
        let site = origin("https://example.com/path");
        document.set_global(Protection::Trackers, false);
        assert!(!document.effective_value(&site, Protection::Trackers));
        document.set_site(site.clone(), Protection::Trackers, true);
        assert!(document.effective_value(&site, Protection::Trackers));
        document.reset_site(&site);
        assert!(!document.effective_value(&site, Protection::Trackers));
    }

    #[test]
    fn site_overrides_are_exact_origin_and_do_not_inherit() {
        let mut document = SiteProtectionDocument::default();
        let root = origin("https://example.com");
        let subdomain = origin("https://sub.example.com");
        let http = origin("http://example.com");
        document.set_site(root.clone(), Protection::Ads, false);
        assert!(!document.effective_value(&root, Protection::Ads));
        assert!(document.effective_value(&subdomain, Protection::Ads));
        assert!(document.effective_value(&http, Protection::Ads));
    }

    #[test]
    fn path_query_and_fragment_do_not_create_different_site_overrides() {
        let mut document = SiteProtectionDocument::default();
        let first = origin("https://example.com/one?q=1#top");
        let second = origin("https://example.com/two?q=2");
        document.set_site(first, Protection::Scripts, false);
        assert!(!document.effective_value(&second, Protection::Scripts));
        assert_eq!(document.sites.len(), 1);
    }

    #[test]
    fn setting_site_to_inherited_value_removes_redundant_override() {
        let mut document = SiteProtectionDocument::default();
        let site = origin("https://example.com");
        document.set_site(site.clone(), Protection::Ads, false);
        document.set_site(site, Protection::Ads, true);
        assert!(document.sites.is_empty());
    }

    #[test]
    fn validates_schema_origins_and_duplicate_sites() {
        let duplicate = SiteProtectionOverride {
            origin: "https://example.com".into(),
            values: BTreeMap::new(),
        };
        let mut document = SiteProtectionDocument {
            sites: vec![duplicate.clone(), duplicate],
            ..Default::default()
        };
        assert_eq!(
            document.validate(),
            Err(SiteProtectionDocumentError::DuplicateOrigin)
        );
        document.sites.clear();
        document.sites.push(SiteProtectionOverride {
            origin: "https://example.com:443".into(),
            values: BTreeMap::new(),
        });
        assert_eq!(
            document.validate(),
            Err(SiteProtectionDocumentError::InvalidOrigin(
                OriginError::NonCanonical
            ))
        );
        document.sites.clear();
        document.schema_version += 1;
        assert_eq!(
            document.validate(),
            Err(SiteProtectionDocumentError::UnsupportedVersion)
        );
    }

    #[test]
    fn credentials_and_non_web_schemes_are_rejected_as_origins() {
        for value in ["file:///tmp/a", "https://user:pass@example.com"] {
            let parsed = OriginKey::from_url(value);
            assert!(parsed.is_err());
        }
    }
}
