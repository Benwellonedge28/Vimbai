//! Replaying the same record reference is the same event. Only a reference not seen before adds one.

use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct Seen(BTreeSet<(String, String)>);

impl Seen {
    /// Record a scoped reference; true only the first time it is seen.
    pub fn first_time(&mut self, scope: &str, reference: &str) -> bool {
        self.0.insert((scope.to_owned(), reference.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replay_adds_nothing() {
        let mut seen = Seen::default();
        assert!(seen.first_time("book-b", "op-1"));
        assert!(!seen.first_time("book-b", "op-1"));
        assert!(seen.first_time("book-c", "op-1"));
    }
}
