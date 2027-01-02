//! A person's display overrides for a Book (hide a column, show amounts in thousands). An override changes how records
//! look, never which records a person can see.

use serde_json::Value;

use crate::errors::BookError;

/// Keys an override may set.
const DISPLAY_KEYS: [&str; 5] = [
    "hidden_columns",
    "amount_scale",
    "date_format",
    "language",
    "theme",
];

/// Check an override before it is saved. Anything that is not a display key is refused by name.
pub fn accept(overrides: &Value) -> Result<(), BookError> {
    let Some(map) = overrides.as_object() else {
        return Err(BookError::InvalidDescriptor(
            "Overrides are a set of named display settings.".into(),
        ));
    };
    match map.keys().find(|key| !DISPLAY_KEYS.contains(&key.as_str())) {
        Some(key) => Err(BookError::Unauthorized(format!(
            "{key} is not a display setting; an override cannot change what is visible."
        ))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_override_cannot_widen_visibility() {
        assert!(accept(&json!({"amount_scale": "thousands"})).is_ok());
        assert!(accept(&json!({"show_other_members": true})).is_err());
    }
}
