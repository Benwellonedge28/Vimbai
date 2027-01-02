//! Telling other parts of the system what happened to a Book. Events carry a version and only what their readers may
//! see, and a sent event is not proof that anyone saw it or that the change it describes is visible.

use serde_json::{json, Value};

use super::Outcome;
use crate::foundation::identity::BookId;

/// The event format this engine writes.
pub const EVENT_VERSION: u32 = 1;

/// Fields an event never carries.
const PRIVATE: [&str; 5] = ["key", "wrapped_key", "secret", "token", "password"];

pub trait EventProvider {
    /// Qualified means the owner accepted the event for delivery, nothing more.
    fn emit(&self, event: &Value) -> Outcome<()>;
}

/// An event about a Book, versioned and with private fields removed.
pub fn event(book: &BookId, kind: &str, details: &Value) -> Value {
    let mut shown = details.clone();
    if let Some(map) = shown.as_object_mut() {
        map.retain(|key, _| !PRIVATE.iter().any(|private| key.contains(private)));
    }
    json!({"version": EVENT_VERSION, "book_id": book.as_str(), "kind": kind, "details": shown})
}

/// Whether a delivery answer shows that a reader saw the change. It never does.
pub fn delivery_shows_visibility(_delivery: &Outcome<()>) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_versioned_redacted_and_not_proof_of_visibility() {
        let sent = event(
            &BookId::parse("b").unwrap(),
            "renamed",
            &json!({"name": "Stall", "wrapped_key": "x"}),
        );
        assert_eq!(sent["version"], json!(EVENT_VERSION));
        assert_eq!(sent["details"], json!({"name": "Stall"}));
        assert!(!delivery_shows_visibility(&Outcome::Qualified(())));
    }
}
