//! A commitment: the digest of canonical bytes together with their format, purpose and Book. Two commitments agree only when all four
//! do; the same digest under another format or purpose is a different commitment.

use crate::canonicalisation::contract::CanonicalBytes;
use crate::canonicalisation::domain_separation::Purpose;
use crate::canonicalisation::version::FormatVersion;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commitment {
    pub format: FormatVersion,
    pub purpose: Purpose,
    pub scope: LedgerScope,
    pub digest: Digest,
}

pub fn commit(bytes: &CanonicalBytes) -> Commitment {
    Commitment {
        format: bytes.version(),
        purpose: bytes.purpose(),
        scope: bytes.scope().clone(),
        digest: Digest::of(bytes),
    }
}

pub fn matches(bytes: &CanonicalBytes, commitment: &Commitment) -> bool {
    commit(bytes) == *commitment
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::journal_encoding::encode_journal;
    use crate::tests::{budget, entry, line};

    #[test]
    fn a_commitment_matches_its_own_bytes_and_not_a_changed_entry() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let bytes = encode_journal(&one, 1, &[0; 32], &mut budget()).unwrap();
        let sealed = commit(&bytes);
        assert!(matches(&bytes, &sealed));
        let changed = entry(
            "b",
            "e1",
            vec![line("1", "cash", "6", "0"), line("2", "sales", "0", "6")],
        );
        assert!(!matches(
            &encode_journal(&changed, 1, &[0; 32], &mut budget()).unwrap(),
            &sealed
        ));
    }
}
