//! The context around a sync conflict. When the two sides name different owners for the same Book, the conflict stays
//! unresolved, whatever the counts on each side.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerConflict {
    Agreed,
    Unresolved,
}

pub fn owners(local: &str, remote: &str, _same_book_counts: bool) -> OwnerConflict {
    if local == remote {
        OwnerConflict::Agreed
    } else {
        OwnerConflict::Unresolved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_owners_stay_unresolved() {
        assert_eq!(owners("rudo", "tariro", true), OwnerConflict::Unresolved);
        assert_eq!(owners("rudo", "rudo", false), OwnerConflict::Agreed);
    }
}
