//! The kinds of relation between Books. A Book changing its own type is not a relation at all: it is the same Book.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationType {
    ParentChild,
    PredecessorSuccessor,
    Related,
}

/// What a change is: the same Book with a new type, or a second Book related to the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    SameBookNewType,
    NewBook(RelationType),
}

pub fn classify(same_book_id: bool, relation: RelationType) -> Change {
    if same_book_id {
        Change::SameBookNewType
    } else {
        Change::NewBook(relation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_change_is_not_a_new_related_book() {
        assert_eq!(
            classify(true, RelationType::PredecessorSuccessor),
            Change::SameBookNewType
        );
        assert_eq!(
            classify(false, RelationType::PredecessorSuccessor),
            Change::NewBook(RelationType::PredecessorSuccessor)
        );
    }
}
