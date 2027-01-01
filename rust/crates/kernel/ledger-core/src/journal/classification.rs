//! The accounting treatment an entry carries: what Accounting decided, at which edition. The kernel never works it out from the entry's
//! words or figures.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Treatment {
    pub category: String,
    pub edition: u32,
}

pub fn treatment(given: Option<Treatment>) -> Result<Treatment, LedgerError> {
    given.ok_or(LedgerError::Unreadable {
        what: "the treatment Accounting decided",
        said: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_treatment_given_none_is_invented() {
        assert!(treatment(None).is_err());
        assert_eq!(
            treatment(Some(Treatment {
                category: "revenue".into(),
                edition: 3
            }))
            .unwrap()
            .edition,
            3
        );
    }
}
