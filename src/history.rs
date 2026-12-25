use url::Url;

const MAX_HISTORY_ENTRY_BYTES: usize = 4096;

/// Small in-memory list of recent web destinations.
///
/// This intentionally stores only the scheme, host, port, and path. Query
/// parameters and fragments are omitted because they can contain search terms,
/// one-time codes, or session tokens. WebKit remains the source of truth for
/// the full back/forward navigation stack.
#[derive(Debug, Clone)]
pub struct VisitHistory {
    entries: Vec<String>,
    capacity: usize,
}

impl VisitHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: Vec::new(),
            capacity: capacity.max(1),
        }
    }

    /// Record a committed HTTP(S) destination without its query or fragment.
    ///
    /// Some sites place credentials in path segments; this conservative
    /// normalization cannot reliably identify or remove those values.
    pub fn record(&mut self, uri: &str) {
        let Ok(mut url) = Url::parse(uri) else {
            return;
        };
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
            return;
        }

        let _ = url.set_username("");
        let _ = url.set_password(None);
        url.set_query(None);
        url.set_fragment(None);
        let safe_uri = url.to_string();
        if safe_uri.len() > MAX_HISTORY_ENTRY_BYTES {
            return;
        }

        self.entries.retain(|entry| entry != &safe_uri);
        self.entries.insert(0, safe_uri);
        self.entries.truncate(self.capacity);
    }

    /// Remove every address from the in-memory recent list.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::{VisitHistory, MAX_HISTORY_ENTRY_BYTES};

    #[test]
    fn newest_visit_is_first() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example");
        history.record("https://two.example");

        assert_eq!(
            history.entries(),
            &["https://two.example/", "https://one.example/"]
        );
    }

    #[test]
    fn revisiting_moves_normalized_address_to_front_without_duplicate() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example/path?session=first#section");
        history.record("https://two.example");
        history.record("https://one.example/path?session=second#other");

        assert_eq!(
            history.entries(),
            &["https://one.example/path", "https://two.example/"]
        );
    }

    #[test]
    fn history_omits_credentials_query_parameters_and_fragments() {
        let mut history = VisitHistory::new(5);
        history.record("https://user:secret@example.com/search?q=private+term&token=secret#results");

        assert_eq!(history.entries(), &["https://example.com/search"]);
    }

    #[test]
    fn ignores_oversized_history_entries() {
        let mut history = VisitHistory::new(5);
        let uri = format!("https://example.com/{}", "x".repeat(MAX_HISTORY_ENTRY_BYTES));

        history.record(&uri);

        assert!(history.entries().is_empty());
    }

    #[test]
    fn history_is_bounded() {
        let mut history = VisitHistory::new(2);
        history.record("https://one.example");
        history.record("https://two.example");
        history.record("https://three.example");

        assert_eq!(
            history.entries(),
            &["https://three.example/", "https://two.example/"]
        );
    }

    #[test]
    fn ignores_empty_and_non_web_addresses() {
        let mut history = VisitHistory::new(3);
        history.record("  ");
        history.record("about:blank");
        history.record("file:///tmp/private");
        history.record("not a URL");

        assert!(history.entries().is_empty());
    }

    #[test]
    fn clear_removes_all_recent_addresses() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example");
        history.record("https://two.example");
        history.clear();

        assert!(history.entries().is_empty());
    }

    #[test]
    fn capacity_is_never_zero() {
        let mut history = VisitHistory::new(0);
        history.record("https://one.example");
        history.record("https://two.example");

        assert_eq!(history.entries(), &["https://two.example/"]);
    }
}
