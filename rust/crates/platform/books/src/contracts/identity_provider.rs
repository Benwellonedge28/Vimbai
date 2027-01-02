//! Who or what a Book is about (a person, a household, a business), resolved by Identity on its own evidence. A login
//! name or the profile label a screen shows is not that answer.

use super::Outcome;

/// The subject a Book records, as Identity resolved it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    pub id: String,
    pub kind: String,
}

pub trait IdentityProvider {
    fn subject(&self, book: &str) -> Outcome<Subject>;
}

/// The subject, only from Identity's own qualified answer; a label never fills the gap.
pub fn subject_of<P: IdentityProvider + ?Sized>(
    provider: &P,
    book: &str,
    _label_shown: &str,
) -> Option<Subject> {
    provider.subject(book).qualified().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Unknown;
    impl IdentityProvider for Unknown {
        fn subject(&self, _: &str) -> Outcome<Subject> {
            Outcome::Unresolved("no subject on record".into())
        }
    }

    #[test]
    fn a_label_does_not_stand_in_for_the_subject() {
        assert_eq!(subject_of(&Unknown, "b", "Company"), None);
    }
}
