//! Whether a JSON object has a field. The three answers are defined in `primitives::values`.

use serde_json::Value;

use crate::errors::{CommonError, FieldRef, Located, ValidationError};
use crate::primitives::values::Presence;

/// The field as it is. Zero, false and empty text are present. Asking something that is not an object is an error.
pub fn field<'a>(object: &'a Value, name: &FieldRef) -> Result<Presence<&'a Value>, Located> {
    let Value::Object(fields) = object else {
        return Err(CommonError::from(ValidationError::Malformed).at(name.clone()));
    };
    Ok(match fields.get(name.as_str()) {
        None => Presence::Absent,
        Some(Value::Null) => Presence::Null,
        Some(value) => Presence::Present(value),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn zero_false_and_empty_text_are_present_and_null_is_not_absent() {
        let object = json!({"zero": 0, "no": false, "empty": "", "null": null});
        let get = |name: &str| field(&object, &FieldRef::new(name).expect("a name"));
        for name in ["zero", "no", "empty"] {
            assert_eq!(get(name), Ok(Presence::Present(&object[name])));
        }
        assert_eq!(get("null"), Ok(Presence::Null));
        assert_eq!(get("nothing"), Ok(Presence::Absent));
        let name = FieldRef::new("zero").expect("a name");
        assert!(field(&json!([]), &name).is_err());
    }
}
