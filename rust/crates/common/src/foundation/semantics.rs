//! Which edition of a meaning applies.

use serde::{Deserialize, Serialize};

use super::types::Name;
use crate::errors::CompatibilityError;

/// A named set of rules and its edition, such as edition 1 of `common.rounding`. Editions count from 1.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "Written")]
pub struct SemanticEdition {
    name: Name,
    edition: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    name: Name,
    edition: u32,
}

impl TryFrom<Written> for SemanticEdition {
    type Error = CompatibilityError;

    fn try_from(written: Written) -> Result<Self, Self::Error> {
        SemanticEdition::new(written.name, written.edition)
    }
}

impl SemanticEdition {
    pub fn new(name: Name, edition: u32) -> Result<Self, CompatibilityError> {
        if edition == 0 {
            return Err(CompatibilityError::UnknownEdition);
        }
        Ok(SemanticEdition { name, edition })
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn edition(&self) -> u32 {
        self.edition
    }
}

/// Accept only the very edition that is required. A later or earlier one may mean something else, so it is refused rather
/// than read as if it were the same.
pub fn validate_semantics(
    actual: &SemanticEdition,
    required: &SemanticEdition,
) -> Result<(), CompatibilityError> {
    if actual.name != required.name {
        Err(CompatibilityError::TypeMismatch)
    } else if actual.edition != required.edition {
        Err(CompatibilityError::UnknownEdition)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meaning(name: &str, edition: u32) -> SemanticEdition {
        SemanticEdition::new(Name::new(name).expect("a name"), edition).expect("an edition")
    }

    #[test]
    fn neither_a_newer_nor_an_older_edition_is_taken_for_the_one_required() {
        let required = meaning("common.rounding", 2);
        assert_eq!(validate_semantics(&required.clone(), &required), Ok(()));
        for edition in [1, 3] {
            assert_eq!(
                validate_semantics(&meaning("common.rounding", edition), &required),
                Err(CompatibilityError::UnknownEdition)
            );
        }
        assert_eq!(
            validate_semantics(&meaning("common.precision", 2), &required),
            Err(CompatibilityError::TypeMismatch)
        );
    }

    #[test]
    fn there_is_no_edition_zero_even_when_read_from_a_file() {
        assert!(SemanticEdition::new(Name::new("a").expect("a name"), 0).is_err());
        assert!(serde_json::from_str::<SemanticEdition>(r#"{"name":"a","edition":0}"#).is_err());
        assert!(serde_json::from_str::<SemanticEdition>(r#"{"name":"a","edition":1}"#).is_ok());
    }
}
