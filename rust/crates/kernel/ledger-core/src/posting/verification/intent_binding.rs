//! A validation result belongs to one intent: the same Book, the same content and the same source edition. A result for an older edition
//! of the source does not validate the intent as it stands.

use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationFor {
    pub book: String,
    pub content: Digest,
    pub source_edition: u32,
}

pub fn validates(result: &ValidationFor, intent: &ValidationFor) -> bool {
    result == intent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn a_result_for_an_older_source_edition_does_not_validate() {
        let digest = Digest {
            purpose_code: Purpose::Transaction.code(),
            bytes: [1; 32],
        };
        let now = ValidationFor {
            book: "b".into(),
            content: digest,
            source_edition: 3,
        };
        assert!(validates(&now.clone(), &now));
        assert!(!validates(
            &ValidationFor {
                source_edition: 2,
                ..now.clone()
            },
            &now
        ));
    }
}
