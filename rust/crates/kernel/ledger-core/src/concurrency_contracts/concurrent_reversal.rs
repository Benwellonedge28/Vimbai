//! Two reversals of one entry sent at once: the store accepts the first it commits and refuses the other. The kernel names the rule; only
//! the store can decide which came first.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;

/// `reversed` maps each original to the reversal the store accepted for it.
pub fn accept_reversal(
    reversed: &mut BTreeMap<String, String>,
    original: &str,
    reversal: &str,
) -> Result<(), LedgerError> {
    match reversed.get(original) {
        Some(existing) if existing == reversal => Ok(()),
        Some(_) => Err(LedgerError::AlreadyReversed {
            entry: original.to_owned(),
        }),
        None => {
            reversed.insert(original.to_owned(), reversal.to_owned());
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_of_two_racing_reversals_is_refused_and_a_repeat_of_the_first_is_the_same() {
        let mut reversed = BTreeMap::new();
        assert!(accept_reversal(&mut reversed, "e1", "r1").is_ok());
        assert!(accept_reversal(&mut reversed, "e1", "r1").is_ok());
        assert!(accept_reversal(&mut reversed, "e1", "r2").is_err());
    }
}
