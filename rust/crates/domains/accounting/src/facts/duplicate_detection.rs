//! Duplicate detection: a retry is the same fact only when its scoped source identity and exact edition match. Two
//! facts for the same amount, or with the same receipt number on paper, are not the same fact.

use std::collections::BTreeMap;

use super::business_fact::BusinessFact;

#[derive(Debug, PartialEq, Eq)]
pub enum Seen {
    New,
    Retry,
    Conflict,
}

#[derive(Default)]
pub struct SeenFacts(BTreeMap<(String, String, String, u32), String>);

impl SeenFacts {
    /// Record a fact, telling a harmless retry from a conflicting reuse of the same identity.
    pub fn record(&mut self, fact: &BusinessFact, fingerprint: &str) -> Seen {
        let key = (
            fact.scope.clone(),
            fact.producer.clone(),
            fact.id.clone(),
            fact.edition,
        );
        match self.0.get(&key) {
            None => {
                self.0.insert(key, fingerprint.to_owned());
                Seen::New
            }
            Some(held) if held == fingerprint => Seen::Retry,
            Some(_) => Seen::Conflict,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::business_fact::sample;
    use super::super::types::FactKind;
    use super::*;

    #[test]
    fn equal_amounts_are_not_retries() {
        let mut seen = SeenFacts::default();
        let first = sample(FactKind::Sale);
        assert_eq!(seen.record(&first, "h1"), Seen::New);
        assert_eq!(seen.record(&first, "h1"), Seen::Retry);
        assert_eq!(seen.record(&first, "h2"), Seen::Conflict);
        let other = BusinessFact {
            id: "fact-2".into(),
            ..first
        };
        assert_eq!(seen.record(&other, "h1"), Seen::New);
    }
}
