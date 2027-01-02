//! Accounting policies: selecting and versioning the policy that applies. This module creates no legal authority and no
//! permission; it only says which approved edition governs a fact, or that none or more than one does.

pub mod approval_requirements;
pub mod book_policy;
pub mod changes;
pub mod defaults;
pub mod effective_dates;
pub mod estimates;
pub mod exceptions;
pub mod inheritance;
pub mod organisation_policy;
pub mod prospective_application;
pub mod registry;
pub mod resolution;
pub mod retrospective_application;
pub mod validation;
pub mod versioning;

/// One approved policy edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edition {
    pub policy: String,
    pub edition: u32,
    pub scope: String,
    pub from: String,
    pub until: Option<String>,
    pub treatment: String,
}

impl Edition {
    pub fn covers(&self, on: &str) -> bool {
        self.from.as_str() <= on && self.until.as_deref().is_none_or(|until| on < until)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edition_covers_a_half_open_interval() {
        let edition = Edition {
            policy: "rev".into(),
            edition: 2,
            scope: "org".into(),
            from: "2026-01-01".into(),
            until: Some("2027-01-01".into()),
            treatment: "over time".into(),
        };
        assert!(edition.covers("2026-12-31"));
        assert!(!edition.covers("2027-01-01"));
    }
}
