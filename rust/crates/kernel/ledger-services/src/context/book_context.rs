//! The Book a request is about, by its stable id and the edition of its record, never by its label. Two Books named alike are two.

use vimbai_ledger_core::foundation::identifiers::BookId;

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BookContext {
    pub id: BookId,
    /// What people call it. It identifies nothing.
    pub label: String,
    /// The edition of the Book's record the request was made against.
    pub edition: u64,
}

impl BookContext {
    pub fn new(id: &str, label: &str, edition: u64) -> Result<Self, ServiceError> {
        Ok(Self {
            id: BookId::new(id)?,
            label: label.to_owned(),
            edition,
        })
    }

    pub fn same_book(&self, other: &BookContext) -> bool {
        self.id == other.id
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"id": self.id.as_str(), "label": self.label, "edition": self.edition})
    }

    pub fn from_json(value: &serde_json::Value) -> Result<Self, ServiceError> {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
        };
        Self::new(
            text("id"),
            text("label"),
            value
                .get("edition")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_books_labelled_b_keep_their_ids_and_editions() {
        let one = BookContext::new("B1", "B", 3).unwrap();
        let two = BookContext::new("B2", "B", 4).unwrap();
        assert!(!one.same_book(&two));
        assert_eq!(BookContext::from_json(&one.to_json()).unwrap(), one);
        assert_eq!(BookContext::from_json(&two.to_json()).unwrap(), two);
    }
}
