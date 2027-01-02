//! A Book's documents, held by the document owner. The record is bound to one Book and edition, and where a change to it
//! stands (planned, applied or interrupted) is kept apart. Transport metadata about a package is not its verified content.

use super::{Binding, Outcome, Stage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentRecord {
    pub binding: Binding,
    pub document: String,
    pub stage: Stage,
    /// Whether the package's actual bytes were verified, not only its headers.
    pub bytes_verified: bool,
}

pub trait DocumentProvider {
    fn record(&self, binding: &Binding, document: &str) -> Outcome<DocumentRecord>;
}

/// Whether a document may be used from a Book now: applied, verified and bound to the Book and edition asked about.
pub fn usable<P: DocumentProvider + ?Sized>(
    provider: &P,
    binding: &Binding,
    document: &str,
) -> bool {
    matches!(
        provider.record(binding, document).qualified(),
        Some(record) if record.binding == *binding && record.stage == Stage::Applied && record.bytes_verified
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    struct Holds(DocumentRecord);
    impl DocumentProvider for Holds {
        fn record(&self, _: &Binding, _: &str) -> Outcome<DocumentRecord> {
            Outcome::Qualified(self.0.clone())
        }
    }

    #[test]
    fn only_an_applied_verified_document_of_this_edition_is_usable() {
        let binding = Binding::new(&BookId::parse("b").unwrap(), 3);
        let record = DocumentRecord {
            binding: binding.clone(),
            document: "lease".into(),
            stage: Stage::Applied,
            bytes_verified: true,
        };
        assert!(usable(&Holds(record.clone()), &binding, "lease"));
        assert!(!usable(
            &Holds(DocumentRecord {
                stage: Stage::Interrupted,
                ..record.clone()
            }),
            &binding,
            "lease"
        ));
        assert!(!usable(
            &Holds(DocumentRecord {
                bytes_verified: false,
                ..record.clone()
            }),
            &binding,
            "lease"
        ));
        let older = Binding::new(&binding.book, 2);
        assert!(!usable(
            &Holds(DocumentRecord {
                binding: older,
                ..record
            }),
            &binding,
            "lease"
        ));
    }
}
