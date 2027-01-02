//! The six profiles stay six. Nothing in the registry merges one into another, however alike two are.

use crate::foundation::book_type::BookTypeId;

/// Whether a Book of one profile may be read as another. Only itself.
pub fn reads_as(one: BookTypeId, other: BookTypeId) -> bool {
    one == other
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_profile_reads_as_another() {
        for one in BookTypeId::ALL {
            for other in BookTypeId::ALL {
                assert_eq!(reads_as(one, other), one == other);
            }
        }
    }
}
