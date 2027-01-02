//! Asking to attach a Book to an organisation. Both sides agree: the Book's owner asks and the organisation accepts.
//! Neither side alone attaches it.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Consents {
    pub book_owner: bool,
    pub organisation: bool,
}

pub fn attached(consents: Consents) -> bool {
    consents.book_owner && consents.organisation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_takes_both_sides() {
        assert!(!attached(Consents {
            book_owner: true,
            organisation: false
        }));
        assert!(!attached(Consents {
            book_owner: false,
            organisation: true
        }));
        assert!(attached(Consents {
            book_owner: true,
            organisation: true
        }));
    }
}
