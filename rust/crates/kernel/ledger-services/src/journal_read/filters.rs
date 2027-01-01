//! What a read is narrowed to. Every filter given must hold; a filter not given is recorded as not given, and narrows nothing, and
//! never takes away the scope the caller is held to.

use vimbai_common::dates::{on_or_after, on_or_before};

use crate::journal_read::journal_reader::JournalRecord;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Filters {
    pub account: Option<String>,
    pub effective_from: Option<String>,
    pub effective_until: Option<String>,
    pub recorded_by: Option<String>,
    pub source: Option<String>,
    pub currency: Option<String>,
}

impl Filters {
    pub fn admits(&self, entry: &JournalRecord) -> bool {
        self.account
            .as_ref()
            .is_none_or(|account| entry.lines.iter().any(|line| &line.account == account))
            && self
                .effective_from
                .as_deref()
                .is_none_or(|first| on_or_after(&entry.effective, first))
            && self
                .effective_until
                .as_deref()
                .is_none_or(|last| on_or_before(&entry.effective, last))
            && self
                .recorded_by
                .as_deref()
                .is_none_or(|last| on_or_before(&entry.recorded, last))
            && self
                .source
                .as_ref()
                .is_none_or(|module| &entry.source.module == module)
            && self
                .currency
                .as_ref()
                .is_none_or(|currency| entry.lines.iter().any(|line| &line.currency == currency))
    }

    /// The filters written out, with each one not given said to be not given.
    pub fn written(&self) -> String {
        let one = |name: &str, value: &Option<String>| {
            format!("{name}={}", value.as_deref().unwrap_or("-"))
        };
        [
            one("account", &self.account),
            one("from", &self.effective_from),
            one("until", &self.effective_until),
            one("recorded_by", &self.recorded_by),
            one("source", &self.source),
            one("currency", &self.currency),
        ]
        .join(";")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_date_is_recorded_as_missing() {
        let with = Filters {
            effective_from: Some("2026-01-01".into()),
            ..Filters::default()
        };
        let without = Filters::default();
        assert_ne!(with.written(), without.written());
        assert!(without.written().contains("from=-"));
    }
}
