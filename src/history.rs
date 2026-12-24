/// Small in-memory list of recently committed page addresses.
///
/// This is intentionally a recent-pages list, not a replacement for WebKit's
/// back/forward navigation stack. WebKit remains the source of truth for that.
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

    /// Put a committed address at the front, removing an older duplicate.
    pub fn record(&mut self, uri: &str) {
        if uri.trim().is_empty() {
            return;
        }

        self.entries.retain(|entry| entry != uri);
        self.entries.insert(0, uri.to_owned());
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
    use super::VisitHistory;

    #[test]
    fn newest_visit_is_first() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example");
        history.record("https://two.example");

        assert_eq!(
            history.entries(),
            &["https://two.example", "https://one.example"]
        );
    }

    #[test]
    fn revisiting_moves_address_to_front_without_duplicate() {
        let mut history = VisitHistory::new(5);
        history.record("https://one.example");
        history.record("https://two.example");
        history.record("https://one.example");

        assert_eq!(
            history.entries(),
            &["https://one.example", "https://two.example"]
        );
    }

    #[test]
    fn history_is_bounded() {
        let mut history = VisitHistory::new(2);
        history.record("https://one.example");
        history.record("https://two.example");
        history.record("https://three.example");

        assert_eq!(
            history.entries(),
            &["https://three.example", "https://two.example"]
        );
    }

    #[test]
    fn ignores_empty_addresses() {
        let mut history = VisitHistory::new(3);
        history.record("  ");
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

        assert_eq!(history.entries(), &["https://two.example"]);
    }
}
