//! The Book a container carries: its id, its type as written, the owner reference, and the cut it was taken at.

use serde_json::{json, Value};

use crate::container::format::profile;
use crate::errors::BookError;
use crate::foundation::book_type::Classification;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookManifest {
    pub book: BookId,
    pub classification: Classification,
    pub owner_ref: String,
    pub through_sequence: i64,
    pub taken_at: String,
}

impl BookManifest {
    pub fn to_json(&self) -> Value {
        json!({
            "book_id": self.book.as_str(),
            "type": profile::write(&self.classification),
            "owner_ref": self.owner_ref,
            "through_sequence": self.through_sequence,
            "taken_at": self.taken_at,
        })
    }

    pub fn from_json(value: &Value) -> Result<Self, BookError> {
        let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default();
        Ok(BookManifest {
            book: BookId::parse(text("book_id"))?,
            classification: profile::read(value.get("type").unwrap_or(&Value::Null)),
            owner_ref: text("owner_ref").to_owned(),
            through_sequence: value
                .get("through_sequence")
                .and_then(Value::as_i64)
                .ok_or_else(|| BookError::InvalidDescriptor("The manifest has no cut.".into()))?,
            taken_at: text("taken_at").to_owned(),
        })
    }
}

#[cfg(test)]
pub(crate) fn sample() -> BookManifest {
    use crate::foundation::book_type::BookTypeId;
    BookManifest {
        book: BookId::parse("b").unwrap(),
        classification: Classification::Resolved {
            profile: BookTypeId::SoleTrader,
            edition: 1,
        },
        owner_ref: "tenancy:owner:u".into(),
        through_sequence: 40,
        taken_at: "2027-01-02T08:00:00Z".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_round_trips_and_a_missing_id_is_refused() {
        assert_eq!(
            BookManifest::from_json(&sample().to_json()).unwrap(),
            sample()
        );
        assert!(BookManifest::from_json(&json!({"through_sequence": 1})).is_err());
    }
}
