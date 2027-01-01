//! What a resolution is asked, bound before anything is resolved: the pinned chart, how the account is selected, the kind it must
//! be, the day it must be usable on and what it is for.

use serde_json::Value;

use crate::account_resolution::purpose_reference::PurposeRef;

/// One copy of a Book's chart, and whether it is the whole chart. A part of a chart can say an account is there; only the whole
/// chart can say one is not.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSnapshot {
    pub edition: u64,
    pub accounts: Vec<Value>,
    pub complete: bool,
}

impl ChartSnapshot {
    pub fn complete(edition: u64, accounts: Vec<Value>) -> Self {
        Self {
            edition,
            accounts,
            complete: true,
        }
    }

    pub fn partial(edition: u64, accounts: Vec<Value>) -> Self {
        Self {
            edition,
            accounts,
            complete: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selector {
    /// An account the caller named by its number.
    Explicit(String),
    /// What the account is for; the chart's role answers it.
    Purpose(PurposeRef),
    /// Words matched against roleless names. Only for a Book opened before roles existed.
    LegacyName(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolutionRequest {
    pub selector: Selector,
    /// The account type the answer must be; empty accepts any.
    pub kind: String,
    /// The day the account must be usable on, when one is given.
    pub effective: Option<String>,
    /// What the posting is, in words, for the evidence.
    pub operation: String,
}

impl ResolutionRequest {
    pub fn explicit(number: &str, kind: &str) -> Self {
        Self {
            selector: Selector::Explicit(number.trim().to_owned()),
            kind: kind.to_owned(),
            effective: None,
            operation: String::new(),
        }
    }

    pub fn purpose(role: &str, kind: &str) -> Self {
        Self {
            selector: Selector::Purpose(PurposeRef::new(role, 1)),
            kind: kind.to_owned(),
            effective: None,
            operation: String::new(),
        }
    }

    pub fn legacy_name(words: &str, kind: &str) -> Self {
        Self {
            selector: Selector::LegacyName(words.trim().to_lowercase()),
            kind: kind.to_owned(),
            effective: None,
            operation: String::new(),
        }
    }

    pub fn on(mut self, day: &str) -> Self {
        self.effective = Some(day.to_owned());
        self
    }

    pub fn for_operation(mut self, operation: &str) -> Self {
        self.operation = operation.to_owned();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_binds_its_selector_kind_day_and_operation() {
        let asked = ResolutionRequest::explicit(" 4000 ", "revenue")
            .on("2026-03-01")
            .for_operation("a sale");
        assert_eq!(asked.selector, Selector::Explicit("4000".into()));
        assert_eq!(asked.effective.as_deref(), Some("2026-03-01"));
        assert!(!ChartSnapshot::partial(1, vec![]).complete);
    }
}
