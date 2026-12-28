//! Names for kinds of value.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};

use super::semantics::{validate_semantics, SemanticEdition};
use crate::errors::{CompatibilityError, RepresentationError};

/// A short fixed name written by a developer, such as `common.money`: lower-case words joined by dots, with digits and
/// underscores. It is compared letter for letter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Name(String);

impl Name {
    pub const LONGEST: usize = 128;

    pub fn new(text: &str) -> Result<Self, RepresentationError> {
        let word = |part: &str| {
            part.starts_with(|c: char| c.is_ascii_lowercase())
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        };
        if text.len() <= Self::LONGEST && text.split('.').all(word) {
            Ok(Name(text.to_string()))
        } else {
            Err(RepresentationError::Malformed)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Name::new(&text).map_err(serde::de::Error::custom)
    }
}

/// The kind of a value, and the edition of the rules that say what it means.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeDescriptor {
    pub kind: Name,
    pub meaning: SemanticEdition,
}

/// Accept a value only if it is of the kind expected, under the same edition. Two kinds that happen to be stored alike are
/// still different.
pub fn validate_type_identity(
    value: &TypeDescriptor,
    expected: &TypeDescriptor,
) -> Result<(), CompatibilityError> {
    if value.kind != expected.kind {
        return Err(CompatibilityError::TypeMismatch);
    }
    validate_semantics(&value.meaning, &expected.meaning)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn described(kind: &str, edition: u32) -> TypeDescriptor {
        TypeDescriptor {
            kind: Name::new(kind).expect("a name"),
            meaning: SemanticEdition::new(Name::new("common.exact").expect("a name"), edition)
                .expect("an edition"),
        }
    }

    #[test]
    fn a_plain_number_is_not_accepted_as_money() {
        let money = described("common.money", 1);
        assert_eq!(validate_type_identity(&money, &money), Ok(()));
        assert_eq!(
            validate_type_identity(&described("common.decimal", 1), &money),
            Err(CompatibilityError::TypeMismatch)
        );
        assert_eq!(
            validate_type_identity(&described("common.money", 2), &money),
            Err(CompatibilityError::UnknownEdition)
        );
    }

    #[test]
    fn a_name_is_lower_case_words_joined_by_dots() {
        for good in ["money", "common.money", "a1_b.c2"] {
            assert_eq!(Name::new(good).expect(good).as_str(), good);
        }
        for bad in ["", ".", "money.", "Money", "1money", "a b", "a..b", "é"] {
            assert!(Name::new(bad).is_err(), "{bad}");
        }
        assert!(Name::new(&"a".repeat(Name::LONGEST + 1)).is_err());
    }

    #[test]
    fn a_description_with_a_field_nobody_knows_is_refused() {
        let written = serde_json::to_value(described("common.money", 1)).expect("json");
        assert_eq!(
            written,
            serde_json::json!({ "kind": "common.money", "meaning": { "name": "common.exact", "edition": 1 } })
        );
        let mut extra = written.clone();
        extra["note"] = serde_json::json!("x");
        assert!(serde_json::from_value::<TypeDescriptor>(written).is_ok());
        assert!(serde_json::from_value::<TypeDescriptor>(extra).is_err());
    }
}
