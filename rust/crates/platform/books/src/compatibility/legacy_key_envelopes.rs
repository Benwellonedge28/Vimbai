//! An older Book key envelope: the Book key wrapped for one member, as the app wrote it. Its kind and version are kept as
//! history; holding an envelope says nothing about whether its member may still open the Book today.

use serde_json::Value;

use crate::errors::BookError;

/// The envelope formats this engine can read.
pub const SUPPORTED: [(&str, u32); 2] = [("rsa-oaep-aes-gcm", 1), ("x25519-aes-gcm", 1)];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub book: String,
    pub member: String,
    pub kind: String,
    pub version: u32,
    /// The wrapped key, as stored. Never unwrapped here.
    pub wrapped: String,
}

/// Read an envelope from a metadata row. An envelope written before kinds were recorded is read as the app's first
/// format, version 1; an unsupported kind or version is refused by name and the row left as it is.
pub fn read(row: &Value) -> Result<Envelope, BookError> {
    let text = |key: &str| {
        row.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let key = text("key");
    let member = match key.strip_prefix("_wrapped_key:") {
        Some(member) => member.to_owned(),
        None if key == "_wrapped_book_key" => text("updated_by"),
        None => {
            return Err(BookError::InvalidDescriptor(format!(
                "{key} is not a key envelope."
            )))
        }
    };
    let kind = match text("envelope_kind") {
        kind if kind.is_empty() => "rsa-oaep-aes-gcm".to_owned(),
        kind => kind,
    };
    let version = row
        .get("envelope_version")
        .and_then(Value::as_u64)
        .and_then(|one| u32::try_from(one).ok())
        .unwrap_or(1);
    if !SUPPORTED.contains(&(kind.as_str(), version)) {
        return Err(BookError::UnsupportedEdition(format!(
            "A {kind} envelope at version {version} cannot be read here; it is kept as it is."
        )));
    }
    Ok(Envelope {
        book: text("book_id"),
        member,
        kind,
        version,
        wrapped: text("value"),
    })
}

/// Whether an envelope lets its member in now. Never on its own: current membership is Tenancy's answer.
pub fn grants_access(_envelope: &Envelope, member_is_active: bool) -> bool {
    member_is_active
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_old_envelope_is_read_as_history_and_grants_nothing_by_itself() {
        let envelope =
            read(&json!({"book_id": "b", "key": "_wrapped_key:user-2", "value": "xyz"})).unwrap();
        assert_eq!(envelope.member, "user-2");
        assert_eq!(
            (envelope.kind.as_str(), envelope.version),
            ("rsa-oaep-aes-gcm", 1)
        );
        assert!(!grants_access(&envelope, false));
        let newer = read(
            &json!({"book_id": "b", "key": "_wrapped_key:u", "envelope_kind": "pq-kem", "envelope_version": 2}),
        );
        assert!(matches!(newer, Err(BookError::UnsupportedEdition(_))));
    }
}
