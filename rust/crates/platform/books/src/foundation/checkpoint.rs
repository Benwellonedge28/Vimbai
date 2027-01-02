//! A checkpoint of a Book: the Book, the point in its history, the descriptor revision and the components it covers. Two
//! checkpoints with equal counts but another Book, another cut or another profile are not the same checkpoint.

use std::collections::BTreeSet;

use super::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub book: BookId,
    /// The position in the Book's history the checkpoint was taken at.
    pub cut: u64,
    pub descriptor_revision: u32,
    pub components: BTreeSet<String>,
    /// How many records it covers. Never enough alone to say two checkpoints agree.
    pub records: u64,
}

impl Checkpoint {
    /// Whether two checkpoints stand on the same basis: the same Book, cut, descriptor and components.
    pub fn same_basis(&self, other: &Checkpoint) -> bool {
        self.book == other.book
            && self.cut == other.cut
            && self.descriptor_revision == other.descriptor_revision
            && self.components == other.components
    }
}

/// What a verified historic checkpoint lets a restored Book do: read its history, and nothing more until the Book's
/// current authority is checked separately.
pub fn restored_history_is_read_only(verified: bool, authority_checked: bool) -> bool {
    !(verified && authority_checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(book: &str, revision: u32) -> Checkpoint {
        Checkpoint {
            book: BookId::parse(book).unwrap(),
            cut: 40,
            descriptor_revision: revision,
            components: ["ledger".to_string(), "documents".to_string()].into(),
            records: 100,
        }
    }

    #[test]
    fn equal_counts_do_not_make_a_swapped_profile_or_another_book_the_same_checkpoint() {
        assert!(at("a", 1).same_basis(&at("a", 1)));
        assert!(!at("a", 1).same_basis(&at("a", 2)));
        assert!(!at("a", 1).same_basis(&at("b", 1)));
        assert!(restored_history_is_read_only(true, false));
        assert!(!restored_history_is_read_only(true, true));
    }
}
