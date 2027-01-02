//! When stored history does not verify, what is recorded is where and how: the Book, the place, what was expected and what was found. The
//! history is never repaired by the check; repair is a separate, approved act.

use crate::integrity::digest::Digest;

#[derive(Debug, PartialEq, Eq)]
pub struct Corruption {
    pub book: String,
    pub at: u64,
    pub expected: Digest,
    pub found: Digest,
}

pub fn corruption(book: &str, at: u64, expected: Digest, found: Digest) -> Option<Corruption> {
    (expected != found).then(|| Corruption {
        book: book.to_owned(),
        at,
        expected,
        found,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn a_mismatch_is_recorded_with_both_values() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        let found = corruption("b", 12, digest(1), digest(2)).unwrap();
        assert_eq!(
            (found.at, found.expected, found.found),
            (12, digest(1), digest(2))
        );
        assert!(corruption("b", 12, digest(1), digest(1)).is_none());
    }
}
