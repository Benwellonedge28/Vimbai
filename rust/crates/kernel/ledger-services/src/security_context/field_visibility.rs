//! Hidden fields are taken out of a record before it is sent, not just hidden on screen.

use serde_json::Value;

pub fn strip(record: &mut Value, hidden: &[&str]) {
    if let Some(fields) = record.as_object_mut() {
        for name in hidden {
            fields.remove(*name);
        }
    }
}
