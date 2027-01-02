//! The components a container carries, each at its schema version.

use serde_json::{json, Value};

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentEntry {
    pub id: String,
    pub schema_version: u32,
}

impl ComponentEntry {
    pub fn to_json(&self) -> Value {
        json!({"id": self.id, "schema_version": self.schema_version})
    }

    pub fn from_json(value: &Value) -> Result<Self, BookError> {
        Ok(ComponentEntry {
            id: value
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| BookError::InvalidDescriptor("A component has no id.".into()))?
                .to_owned(),
            schema_version: value
                .get("schema_version")
                .and_then(Value::as_u64)
                .and_then(|one| u32::try_from(one).ok())
                .ok_or_else(|| {
                    BookError::InvalidDescriptor("A component has no schema version.".into())
                })?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_component_entry_round_trips() {
        let entry = ComponentEntry {
            id: "ledger".into(),
            schema_version: 2,
        };
        assert_eq!(ComponentEntry::from_json(&entry.to_json()).unwrap(), entry);
    }
}
