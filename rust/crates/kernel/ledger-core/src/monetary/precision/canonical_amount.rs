//! The one way an amount is written for commitment: six places, every one shown. The text someone sent, such as "25" or "25.0", may be
//! kept beside it, but it is the canonical form that is committed.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::monetary::precision::scale_constraints::{journal_text, within_journal_scale};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalAmount {
    pub canonical: String,
    pub as_sent: String,
}

pub fn canonical(sent: &str) -> Result<CanonicalAmount, LedgerError> {
    let amount = Money::parse(sent).map_err(|_| LedgerError::Unreadable {
        what: "an amount",
        said: String::new(),
    })?;
    if !within_journal_scale(&amount) {
        return Err(LedgerError::TooManyPlaces { line: 0 });
    }
    Ok(CanonicalAmount {
        canonical: journal_text(&amount),
        as_sent: sent.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_five_however_written_commits_the_same_and_keeps_how_it_was_sent() {
        let a = canonical("25").unwrap();
        let b = canonical("25.000").unwrap();
        assert_eq!(a.canonical, "25.000000");
        assert_eq!(a.canonical, b.canonical);
        assert_ne!(a.as_sent, b.as_sent);
        assert!(canonical("25.0000001").is_err());
    }
}
