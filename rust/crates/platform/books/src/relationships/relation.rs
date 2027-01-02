//! A relation between two Books, as proposed and as applied. Proposing a predecessor and successor links them; who may
//! act in each stays exactly as it was.

use super::relation_type::RelationType;
use crate::contracts::Stage;
use crate::errors::BookError;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    pub from: BookId,
    pub to: BookId,
    pub kind: RelationType,
    pub stage: Stage,
}

pub fn propose(from: &BookId, to: &BookId, kind: RelationType) -> Result<Relation, BookError> {
    if from == to {
        return Err(BookError::InvalidDescriptor(
            "A Book is not related to itself.".into(),
        ));
    }
    Ok(Relation {
        from: from.clone(),
        to: to.clone(),
        kind,
        stage: Stage::Planned,
    })
}

/// Whether a relation gives the members of one Book a role in the other. It does not.
pub fn combines_authority(_relation: &Relation) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relation_links_but_does_not_combine() {
        let a = BookId::parse("a").unwrap();
        let relation = propose(
            &a,
            &BookId::parse("b").unwrap(),
            RelationType::PredecessorSuccessor,
        )
        .unwrap();
        assert_eq!(relation.stage, Stage::Planned);
        assert!(!combines_authority(&relation));
        assert!(propose(&a, &a, RelationType::Related).is_err());
    }
}
