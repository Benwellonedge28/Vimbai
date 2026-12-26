//! Checking the shape of a JSON object before its fields are used.

use serde_json::Value;

use super::field;
use crate::errors::{CommonError, FieldRef, Located, ValidationError};
use crate::primitives::values::Presence;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Flag,
    Number,
    List,
    Object,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldRule {
    pub name: FieldRef,
    pub kind: FieldKind,
    pub required: bool,
}

/// Everything found wrong at once, so that a person can correct it in one go.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    /// In the order of the rules.
    pub failures: Vec<Located>,
    /// How many fields no rule names. Their names came from outside and are not repeated.
    pub unknown: usize,
}

impl Checked {
    pub fn passed(&self) -> bool {
        self.failures.is_empty() && self.unknown == 0
    }
}

/// A field that is null is wrong, required or not. Two rules for one field are an error of the caller.
pub fn check_fields(object: &Value, rules: &[FieldRule]) -> Result<Checked, CommonError> {
    let Value::Object(fields) = object else {
        return Err(ValidationError::Malformed.into());
    };
    let named = |name: &str| {
        rules
            .iter()
            .filter(|rule| rule.name.as_str() == name)
            .count()
    };
    if rules.iter().any(|rule| named(rule.name.as_str()) > 1) {
        return Err(ValidationError::Conflict.into());
    }
    let mut checked = Checked {
        failures: Vec::new(),
        unknown: fields.keys().filter(|name| named(name) == 0).count(),
    };
    for rule in rules {
        let wrong = match field(object, &rule.name) {
            Ok(Presence::Absent) if rule.required => ValidationError::Missing,
            Ok(Presence::Null) => ValidationError::Null,
            Ok(Presence::Present(value)) if kind_of(value) != Some(rule.kind) => {
                ValidationError::Malformed
            }
            Ok(_) => continue,
            Err(failure) => {
                checked.failures.push(failure);
                continue;
            }
        };
        let failure = CommonError::from(wrong).at(rule.name.clone());
        checked.failures.push(failure);
    }
    Ok(checked)
}

fn kind_of(value: &Value) -> Option<FieldKind> {
    match value {
        Value::Null => None,
        Value::Bool(_) => Some(FieldKind::Flag),
        Value::Number(_) => Some(FieldKind::Number),
        Value::String(_) => Some(FieldKind::Text),
        Value::Array(_) => Some(FieldKind::List),
        Value::Object(_) => Some(FieldKind::Object),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rule(name: &str, kind: FieldKind, required: bool) -> FieldRule {
        FieldRule {
            name: FieldRef::new(name).expect("a name"),
            kind,
            required,
        }
    }

    #[test]
    fn everything_wrong_is_named_at_once_and_nothing_typed_is_repeated() {
        let rules = [
            rule("date", FieldKind::Text, true),
            rule("lines", FieldKind::List, true),
            rule("note", FieldKind::Text, false),
            rule("paid", FieldKind::Flag, true),
        ];
        let good = json!({"date": "", "lines": [], "paid": false});
        assert!(check_fields(&good, &rules).expect("checked").passed());

        let bad = json!({"date": 5, "note": null, "paid": true, "secret": "hunter2"});
        let checked = check_fields(&bad, &rules).expect("checked");
        let found: Vec<String> = checked.failures.iter().map(Located::to_string).collect();
        assert_eq!(
            found,
            [
                "date: not written correctly",
                "lines: required but absent",
                "note: required but null"
            ]
        );
        assert_eq!(checked.unknown, 1);
        assert!(!format!("{checked:?}").contains("secret"));
    }

    #[test]
    fn something_that_is_not_an_object_and_two_rules_for_one_field_are_refused() {
        let twice = [
            rule("a", FieldKind::Text, true),
            rule("a", FieldKind::Flag, true),
        ];
        assert!(check_fields(&json!({}), &twice).is_err());
        assert!(check_fields(&json!([]), &twice[..1]).is_err());
    }
}
