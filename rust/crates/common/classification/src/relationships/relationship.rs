//! One relationship between two categories of one edition.

use std::fmt;

use crate::identity::ConceptId;
use crate::ClassificationError;

/// Read as "from *type* to". Narrower is Broader read the other way, and Predecessor is Successor read the other way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RelationshipType {
    /// "to" is the broader category of "from".
    Broader,
    Related,
    Equivalent,
    /// "from" replaced "to".
    Successor,
    /// "from" is a member of the collection "to".
    Member,
    PartiallyOverlapping,
    Disjoint,
}

impl RelationshipType {
    pub const ALL: [Self; 7] = [
        Self::Broader,
        Self::Related,
        Self::Equivalent,
        Self::Successor,
        Self::Member,
        Self::PartiallyOverlapping,
        Self::Disjoint,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Broader => "broader",
            Self::Related => "related",
            Self::Equivalent => "equivalent",
            Self::Successor => "successor",
            Self::Member => "member",
            Self::PartiallyOverlapping => "partially_overlapping",
            Self::Disjoint => "disjoint",
        }
    }

    /// Whether a chain of these may not come back to where it began.
    pub fn is_hierarchical(self) -> bool {
        matches!(self, Self::Broader | Self::Successor)
    }
}

impl fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConceptRelationship {
    pub from: ConceptId,
    pub kind: RelationshipType,
    pub to: ConceptId,
}

impl ConceptRelationship {
    pub fn new(
        from: ConceptId,
        kind: RelationshipType,
        to: ConceptId,
    ) -> Result<Self, ClassificationError> {
        if from == to {
            return Err(ClassificationError::Definition(format!(
                "{from} cannot be {kind} itself"
            )));
        }
        Ok(Self { from, kind, to })
    }

    pub fn broader(narrower: &ConceptId, broader: &ConceptId) -> Result<Self, ClassificationError> {
        Self::new(narrower.clone(), RelationshipType::Broader, broader.clone())
    }
}
