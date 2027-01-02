//! When the Book being restored already exists: open the existing one, restore into it as the same Book, or make an
//! independent copy. Finding the same id is never a reason to overwrite.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    OpenExisting,
    RestoreSameBook,
    IndependentCopy,
}

pub fn overwrites(choice: Choice, confirmed_by_owner: bool) -> bool {
    choice == Choice::RestoreSameBook && confirmed_by_owner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_collision_is_not_permission_to_overwrite() {
        assert!(!overwrites(Choice::RestoreSameBook, false));
        assert!(!overwrites(Choice::IndependentCopy, true));
        assert!(overwrites(Choice::RestoreSameBook, true));
    }
}
