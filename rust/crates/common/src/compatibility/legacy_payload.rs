//! Text fields read the old way, where anything missing became empty.

use serde_json::Value;

use crate::primitives::values::Presence;

/// What the old reader answered, and what was really there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegacyText<'a> {
    /// Empty when there was no text.
    pub text: &'a str,
    /// The field itself, also when it is not text.
    pub was: Presence<&'a Value>,
}

/// The same answer as `payload_text`, for users that still depend on it, with the evidence needed to stop depending on it.
pub fn legacy_text<'a>(payload: &'a Value, key: &str) -> LegacyText<'a> {
    let was = match payload.get(key) {
        None => Presence::Absent,
        Some(Value::Null) => Presence::Null,
        Some(value) => Presence::Present(value),
    };
    let text = match was {
        Presence::Present(Value::String(text)) => text,
        _ => "",
    };
    LegacyText { text, was }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normal::payload_text;
    use serde_json::json;

    #[test]
    fn the_old_answer_stays_and_what_was_there_is_told_as_well() {
        let payload = json!({"text": "x", "empty": "", "null": null, "number": 5});
        for (key, was) in [
            ("text", Presence::Present(&payload["text"])),
            ("empty", Presence::Present(&payload["empty"])),
            ("null", Presence::Null),
            ("number", Presence::Present(&payload["number"])),
            ("nothing", Presence::Absent),
        ] {
            let read = legacy_text(&payload, key);
            assert_eq!(read.text, payload_text(&payload, key), "{key}");
            assert_eq!(read.was, was, "{key}");
        }
    }
}
