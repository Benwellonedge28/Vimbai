//! The rule the store applies when a proposal commits: replace the tip only if it is still the tip the proposal was built on.

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;

pub fn swap_tip(current: &mut Digest, expected: Digest, new: Digest) -> Result<(), LedgerError> {
    if *current != expected {
        return Err(LedgerError::ChainBroken {
            sequence: 0,
            why: "the history moved on since this entry was prepared".to_owned(),
        });
    }
    *current = new;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn of_two_entries_prepared_on_one_tip_only_the_first_commits() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        let mut tip = digest(0);
        assert!(swap_tip(&mut tip, digest(0), digest(1)).is_ok());
        assert!(swap_tip(&mut tip, digest(0), digest(2)).is_err());
        assert_eq!(tip, digest(1));
    }
}
