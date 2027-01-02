//! A Book's keys, held by their owner. Books sees references and scope, never key material, and never decides
//! membership from who holds a key: having an envelope, restored or not, does not make anyone a writer.

use super::Outcome;
use crate::foundation::identity::BookId;

/// A reference to key material the key owner holds for one Book and member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyReference {
    pub book: BookId,
    pub member: String,
    pub reference: String,
}

pub trait KeyProvider {
    fn reference(&self, book: &BookId, member: &str) -> Outcome<KeyReference>;
}

/// Whether `member` may write. Only current membership answers; a key reference is beside the point.
pub fn may_write(_key: &Outcome<KeyReference>, current_writer: bool) -> bool {
    current_writer
}

/// The reference for this Book and member, or unresolved when the owner answers about something else or not at all.
pub fn reference_for<P: KeyProvider + ?Sized>(
    provider: &P,
    book: &BookId,
    member: &str,
) -> Outcome<KeyReference> {
    match provider.reference(book, member) {
        Outcome::Qualified(found) if &found.book == book && found.member == member => {
            Outcome::Qualified(found)
        }
        Outcome::Qualified(_) => {
            Outcome::Unresolved("The key owner answered about another Book or member.".into())
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Holds;
    impl KeyProvider for Holds {
        fn reference(&self, book: &BookId, member: &str) -> Outcome<KeyReference> {
            Outcome::Qualified(KeyReference {
                book: book.clone(),
                member: member.into(),
                reference: "k1".into(),
            })
        }
    }

    #[test]
    fn holding_a_key_never_makes_a_writer() {
        let book = BookId::parse("b").unwrap();
        let key = reference_for(&Holds, &book, "u");
        assert!(key.is_qualified());
        assert!(!may_write(&key, false));
    }
}
