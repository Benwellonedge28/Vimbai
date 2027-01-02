//! The Book type a container carries, written as the registry's stable id with its edition, or as the older tier
//! exactly as stored. Reading it never turns an older tier into a profile.

use serde_json::{json, Value};

use crate::foundation::book_type::{BookTypeId, Classification};

pub fn write(classification: &Classification) -> Value {
    match classification {
        Classification::Resolved { profile, edition } => {
            json!({"book_type": profile.id(), "edition": edition})
        }
        Classification::Unresolved { legacy_tier } => {
            json!({"book_type": Value::Null, "legacy_tier": legacy_tier})
        }
    }
}

pub fn read(value: &Value) -> Classification {
    let edition = value
        .get("edition")
        .and_then(Value::as_u64)
        .and_then(|one| u32::try_from(one).ok());
    match (
        value
            .get("book_type")
            .and_then(Value::as_str)
            .map(BookTypeId::parse),
        edition,
    ) {
        (Some(Ok(profile)), Some(edition)) => Classification::Resolved { profile, edition },
        _ => Classification::Unresolved {
            legacy_tier: value
                .get("legacy_tier")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_and_tiers_round_trip_as_they_were() {
        for profile in BookTypeId::ALL {
            let kind = Classification::Resolved {
                profile,
                edition: 2,
            };
            assert_eq!(read(&write(&kind)), kind);
        }
        let legacy = Classification::Unresolved {
            legacy_tier: Some("nonprofit".into()),
        };
        assert_eq!(read(&write(&legacy)), legacy);
        assert_eq!(
            read(&json!({"book_type": "vimbai.book.unknown", "edition": 1})),
            Classification::Unresolved { legacy_tier: None }
        );
    }
}
