//! Whether a value is there.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::errors::ValidationError;

/// Not mentioned, said to be nothing, or given. Zero, false and empty text are given.
///
/// On a field of a struct read from JSON use `#[serde(default, skip_serializing_if = "Presence::is_absent")]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Presence<T> {
    #[default]
    Absent,
    Null,
    Present(T),
}

impl<T> Presence<T> {
    pub fn is_absent(&self) -> bool {
        matches!(self, Presence::Absent)
    }

    /// The value, or which way it is missing.
    pub fn required(self) -> Result<T, ValidationError> {
        match self {
            Presence::Absent => Err(ValidationError::Missing),
            Presence::Null => Err(ValidationError::Null),
            Presence::Present(value) => Ok(value),
        }
    }

    pub fn as_ref(&self) -> Presence<&T> {
        match self {
            Presence::Absent => Presence::Absent,
            Presence::Null => Presence::Null,
            Presence::Present(value) => Presence::Present(value),
        }
    }
}

impl<T: Serialize> Serialize for Presence<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Presence::Absent => Err(serde::ser::Error::custom(
                "an absent value has to be left out",
            )),
            Presence::Null => serializer.serialize_none(),
            Presence::Present(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Presence<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let read = Option::<T>::deserialize(deserializer)?;
        Ok(read.map_or(Presence::Null, Presence::Present))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Change {
        #[serde(default, skip_serializing_if = "Presence::is_absent")]
        note: Presence<String>,
    }

    #[test]
    fn left_out_null_and_empty_are_three_answers_and_survive_a_file() {
        for (text, note) in [
            ("{}", Presence::Absent),
            (r#"{"note":null}"#, Presence::Null),
            (r#"{"note":""}"#, Presence::Present(String::new())),
        ] {
            let change = Change { note };
            assert_eq!(serde_json::from_str::<Change>(text).expect("read"), change);
            assert_eq!(serde_json::to_string(&change).expect("written"), text);
        }
    }

    #[test]
    fn a_missing_value_does_not_become_a_default() {
        assert_eq!(
            Presence::<u8>::Absent.required(),
            Err(ValidationError::Missing)
        );
        assert_eq!(Presence::<u8>::Null.required(), Err(ValidationError::Null));
        assert_eq!(Presence::Present(0_u8).required(), Ok(0));
        assert!(serde_json::to_string(&Presence::<u8>::Absent).is_err());
    }
}
