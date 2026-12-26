//! A place in one particular sequence.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::errors::CompatibilityError;
use crate::primitives::identifiers::Identifier;

/// Which sequence, and how far along it. Number 5 of one sequence and number 5 of another are not the same place.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequencePlace {
    pub sequence: Identifier,
    pub ordinal: u64,
}

impl SequencePlace {
    pub fn new(sequence: Identifier, ordinal: u64) -> Self {
        SequencePlace { sequence, ordinal }
    }
}

/// Which place comes first. Places in two sequences have no order, and no place says when something happened.
pub fn compare_places(
    a: &SequencePlace,
    b: &SequencePlace,
) -> Result<Ordering, CompatibilityError> {
    if a.sequence == b.sequence {
        Ok(a.ordinal.cmp(&b.ordinal))
    } else {
        Err(CompatibilityError::TypeMismatch)
    }
}
