//! Pure permission policy model. This module does not grant WebKit permissions
//! or perform filesystem/network operations.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use url::Url;

pub const PERMISSION_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OriginKey(String);

impl OriginKey {
    /// Build an exact HTTP(S) origin key, normalizing IDNs and default ports.
    /// Paths, queries, and fragments do not participate in origin identity.
    pub fn from_url(input: &str) -> Result<Self, OriginError> {
        let url = Url::parse(input).map_err(|_| OriginError::InvalidUrl)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(OriginError::UnsupportedScheme);
        }
        if url.host_str().is_none() {
            return Err(OriginError::MissingHost);
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(OriginError::Credentials);
        }
        let origin = url.origin().ascii_serialization();
        if origin == "null" {
            return Err(OriginError::OpaqueOrigin);
        }
        Ok(Self(origin))
    }

    /// Validate a serialized key read from persistent storage.
    pub fn parse_canonical(value: &str) -> Result<Self, OriginError> {
        let parsed = Self::from_url(value)?;
        if parsed.0 != value {
            return Err(OriginError::NonCanonical);
        }
        Ok(parsed)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginError {
    InvalidUrl,
    UnsupportedScheme,
    MissingHost,
    Credentials,
    OpaqueOrigin,
    NonCanonical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
    Camera,
    Microphone,
    Geolocation,
    Notifications,
    Clipboard,
    PointerLock,
    Fullscreen,
}

impl Capability {
    /// Only capabilities deliberately modeled by Caldris are accepted.
    pub fn from_webkit_name(name: &str) -> Option<Self> {
        match name {
            "camera" => Some(Self::Camera),
            "microphone" => Some(Self::Microphone),
            "geolocation" => Some(Self::Geolocation),
            "clipboard-read" => Some(Self::Clipboard),
            // Notifications require WebContext initialization before new web
            // processes are created; do not report stored state until that
            // separate path is integrated.
            // Fullscreen and pointer lock are handled as permission-request
            // events, not assumed to be query-permission-state descriptors.
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    Ask,
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PermissionKey {
    pub origin: OriginKey,
    pub capability: Capability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoredPermission {
    pub origin: String,
    pub capability: Capability,
    pub decision: Decision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionDocument {
    pub schema_version: u32,
    pub entries: Vec<StoredPermission>,
}

impl Default for PermissionDocument {
    fn default() -> Self {
        Self {
            schema_version: PERMISSION_SCHEMA_VERSION,
            entries: Vec::new(),
        }
    }
}

impl PermissionDocument {
    /// Reject unknown schema versions, noncanonical origins, Ask entries,
    /// and duplicate origin/capability pairs instead of guessing.
    pub fn validate(&self) -> Result<(), DocumentError> {
        if self.schema_version != PERMISSION_SCHEMA_VERSION {
            return Err(DocumentError::UnsupportedVersion);
        }

        let mut seen = BTreeSet::new();
        for entry in &self.entries {
            if entry.decision == Decision::Ask {
                return Err(DocumentError::AskMustNotBeStored);
            }
            let origin =
                OriginKey::parse_canonical(&entry.origin).map_err(DocumentError::InvalidOrigin)?;
            let key = PermissionKey {
                origin,
                capability: entry.capability,
            };
            if !seen.insert(key) {
                return Err(DocumentError::DuplicateEntry);
            }
        }
        Ok(())
    }

    pub fn set(&mut self, origin: OriginKey, capability: Capability, decision: Decision) {
        self.entries
            .retain(|entry| entry.origin != origin.as_str() || entry.capability != capability);
        if decision != Decision::Ask {
            self.entries.push(StoredPermission {
                origin: origin.0,
                capability,
                decision,
            });
            self.entries
                .sort_by(|a, b| (&a.origin, a.capability).cmp(&(&b.origin, b.capability)));
        }
    }

    /// Return only persistent notification decisions suitable for WebKit's
    /// process-wide initialization API. Temporary per-tab decisions are not
    /// represented in this document and Ask is the implicit default.
    pub fn notification_origins(&self) -> (Vec<String>, Vec<String>) {
        let mut allowed = Vec::new();
        let mut disallowed = Vec::new();

        for entry in &self.entries {
            if entry.capability != Capability::Notifications {
                continue;
            }
            match entry.decision {
                Decision::Allow => allowed.push(entry.origin.clone()),
                Decision::Deny => disallowed.push(entry.origin.clone()),
                Decision::Ask => {}
            }
        }

        (allowed, disallowed)
    }

    pub fn decision(&self, origin: &OriginKey, capability: Capability) -> Decision {
        self.entries
            .iter()
            .find(|entry| entry.origin == origin.as_str() && entry.capability == capability)
            .map(|entry| entry.decision)
            .unwrap_or(Decision::Ask)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentError {
    UnsupportedVersion,
    InvalidOrigin(OriginError),
    AskMustNotBeStored,
    DuplicateEntry,
}

/// In-memory overlay for per-tab decisions. It is intentionally not serializable.
#[derive(Debug, Clone, Default)]
pub struct PermissionPolicy {
    persistent: PermissionDocument,
    temporary: BTreeMap<(u64, PermissionKey), Decision>,
}

impl PermissionPolicy {
    pub fn from_document(document: PermissionDocument) -> Result<Self, DocumentError> {
        document.validate()?;
        Ok(Self {
            persistent: document,
            temporary: BTreeMap::new(),
        })
    }

    pub fn document(&self) -> &PermissionDocument {
        &self.persistent
    }

    pub fn decide(&self, tab_id: u64, key: &PermissionKey) -> Decision {
        self.temporary
            .get(&(tab_id, key.clone()))
            .copied()
            .unwrap_or_else(|| self.persistent.decision(&key.origin, key.capability))
    }

    pub fn set_persistent(&mut self, key: PermissionKey, decision: Decision) {
        // A new persistent choice must not remain shadowed by an older
        // per-tab override for the same origin and capability.
        self.temporary
            .retain(|(_, temporary_key), _| temporary_key != &key);
        self.persistent.set(key.origin, key.capability, decision);
    }

    pub fn set_temporary(&mut self, tab_id: u64, key: PermissionKey, decision: Decision) {
        if decision == Decision::Ask {
            self.temporary.remove(&(tab_id, key));
        } else {
            self.temporary.insert((tab_id, key), decision);
        }
    }

    pub fn clear_tab(&mut self, tab_id: u64) {
        self.temporary.retain(|(owner, _), _| *owner != tab_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(uri: &str, capability: Capability) -> PermissionKey {
        PermissionKey {
            origin: OriginKey::from_url(uri).unwrap(),
            capability,
        }
    }

    #[test]
    fn origin_ignores_path_and_normalizes_default_ports() {
        let a = OriginKey::from_url("https://example.com/a?q=1").unwrap();
        let b = OriginKey::from_url("https://example.com:443/other").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.as_str(), "https://example.com");
    }

    #[test]
    fn origin_keeps_scheme_and_non_default_port_distinct() {
        let https = OriginKey::from_url("https://example.com").unwrap();
        let http = OriginKey::from_url("http://example.com").unwrap();
        let custom_port = OriginKey::from_url("https://example.com:8443").unwrap();
        assert_ne!(https, http);
        assert_ne!(https, custom_port);
    }

    #[test]
    fn origin_does_not_inherit_to_subdomains_or_similar_suffixes() {
        let root = OriginKey::from_url("https://example.com").unwrap();
        let subdomain = OriginKey::from_url("https://sub.example.com").unwrap();
        let deceptive = OriginKey::from_url("https://notexample.com").unwrap();
        assert_ne!(root, subdomain);
        assert_ne!(root, deceptive);
    }

    #[test]
    fn origin_normalizes_idn_to_ascii() {
        let unicode = OriginKey::from_url("https://mañana.example").unwrap();
        let ascii = OriginKey::from_url("https://xn--maana-pta.example").unwrap();
        assert_eq!(unicode, ascii);
    }

    #[test]
    fn rejects_non_web_schemes_and_embedded_credentials() {
        assert_eq!(
            OriginKey::from_url("file:///tmp/a"),
            Err(OriginError::UnsupportedScheme)
        );
        assert_eq!(
            OriginKey::from_url("data:text/plain,hi"),
            Err(OriginError::UnsupportedScheme)
        );
        assert_eq!(
            OriginKey::from_url("https://user:pass@example.com"),
            Err(OriginError::Credentials)
        );
    }

    #[test]
    fn persistent_ask_removes_entry_and_missing_defaults_to_ask() {
        let origin = OriginKey::from_url("https://example.com").unwrap();
        let mut document = PermissionDocument::default();
        assert_eq!(
            document.decision(&origin, Capability::Camera),
            Decision::Ask
        );
        document.set(origin.clone(), Capability::Camera, Decision::Allow);
        assert_eq!(
            document.decision(&origin, Capability::Camera),
            Decision::Allow
        );
        document.set(origin.clone(), Capability::Camera, Decision::Ask);
        assert_eq!(
            document.decision(&origin, Capability::Camera),
            Decision::Ask
        );
        assert!(document.entries.is_empty());
    }

    #[test]
    fn temporary_decision_overrides_persistent_and_is_tab_scoped() {
        let mut policy = PermissionPolicy::default();
        let permission = key("https://example.com", Capability::Camera);
        policy.set_persistent(permission.clone(), Decision::Deny);
        policy.set_temporary(7, permission.clone(), Decision::Allow);
        assert_eq!(policy.decide(7, &permission), Decision::Allow);
        assert_eq!(policy.decide(8, &permission), Decision::Deny);
        policy.clear_tab(7);
        assert_eq!(policy.decide(7, &permission), Decision::Deny);
    }

    #[test]
    fn persistent_decision_replaces_temporary_overrides_for_same_permission() {
        let mut policy = PermissionPolicy::default();
        let permission = key("https://example.com", Capability::Camera);
        policy.set_temporary(3, permission.clone(), Decision::Allow);
        policy.set_temporary(8, permission.clone(), Decision::Deny);

        policy.set_persistent(permission.clone(), Decision::Deny);

        assert_eq!(policy.decide(3, &permission), Decision::Deny);
        assert_eq!(policy.decide(8, &permission), Decision::Deny);
        assert_eq!(policy.decide(12, &permission), Decision::Deny);
        assert!(policy.temporary.is_empty());
    }

    #[test]
    fn temporary_ask_clears_only_that_tab_override() {
        let mut policy = PermissionPolicy::default();
        let permission = key("https://example.com", Capability::Camera);
        policy.set_temporary(3, permission.clone(), Decision::Allow);
        policy.set_temporary(3, permission.clone(), Decision::Ask);
        assert_eq!(policy.decide(3, &permission), Decision::Ask);
    }

    #[test]
    fn document_rejects_unknown_version_duplicate_and_ask_entries() {
        let origin = "https://example.com".to_string();
        let entry = StoredPermission {
            origin: origin.clone(),
            capability: Capability::Camera,
            decision: Decision::Allow,
        };
        let mut document = PermissionDocument {
            schema_version: PERMISSION_SCHEMA_VERSION,
            entries: vec![entry.clone(), entry.clone()],
        };
        assert_eq!(document.validate(), Err(DocumentError::DuplicateEntry));
        document.entries.truncate(1);
        document.entries[0].decision = Decision::Ask;
        assert_eq!(document.validate(), Err(DocumentError::AskMustNotBeStored));
        document.entries[0].decision = Decision::Deny;
        document.schema_version += 1;
        assert_eq!(document.validate(), Err(DocumentError::UnsupportedVersion));
    }

    #[test]
    fn rejects_noncanonical_persisted_origin() {
        let document = PermissionDocument {
            schema_version: PERMISSION_SCHEMA_VERSION,
            entries: vec![StoredPermission {
                origin: "https://example.com:443".to_string(),
                capability: Capability::Camera,
                decision: Decision::Allow,
            }],
        };
        assert_eq!(
            document.validate(),
            Err(DocumentError::InvalidOrigin(OriginError::NonCanonical))
        );
    }

    #[test]
    fn notification_origins_include_only_persistent_notification_allow_and_deny() {
        let document = PermissionDocument {
            entries: vec![
                StoredPermission {
                    origin: "https://allow.example".to_string(),
                    capability: Capability::Notifications,
                    decision: Decision::Allow,
                },
                StoredPermission {
                    origin: "https://deny.example".to_string(),
                    capability: Capability::Notifications,
                    decision: Decision::Deny,
                },
                StoredPermission {
                    origin: "https://camera.example".to_string(),
                    capability: Capability::Camera,
                    decision: Decision::Allow,
                },
            ],
            ..Default::default()
        };

        let (allowed, disallowed) = document.notification_origins();
        assert_eq!(allowed, vec!["https://allow.example"]);
        assert_eq!(disallowed, vec!["https://deny.example"]);
    }

    #[test]
    fn unknown_webkit_capabilities_are_not_mapped() {
        assert_eq!(
            Capability::from_webkit_name("camera"),
            Some(Capability::Camera)
        );
        assert_eq!(Capability::from_webkit_name("notifications"), None);
        assert_eq!(Capability::from_webkit_name("device-info"), None);
        assert_eq!(
            Capability::from_webkit_name("WebKitXRPermissionRequest"),
            None
        );
    }
}
