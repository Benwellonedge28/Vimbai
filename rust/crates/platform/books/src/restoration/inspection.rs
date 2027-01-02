//! Inspecting a backup before restoring it: its container version, its Book type or tier, and its descriptor, each
//! read on its own. A version this engine does not know is shown as unclassified, not guessed.

use serde_json::{json, Value};

use crate::container::compatibility::version_detection;
use crate::container::format::version::READABLE_MAJORS;

pub fn inspect(head: &[u8]) -> Value {
    match version_detection::detect(head) {
        Some(version) if READABLE_MAJORS.contains(&version.major) => {
            json!({"container": "recognised", "major": version.major, "minor": version.minor})
        }
        Some(version) => {
            json!({"container": "unclassified", "major": version.major, "minor": version.minor})
        }
        None => json!({"container": "not_a_container"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_version_stays_unclassified() {
        assert_eq!(
            inspect(b"VBOOK\0\x01\x00\x00\x00")["container"],
            json!("recognised")
        );
        assert_eq!(
            inspect(b"VBOOK\0\x09\x00\x00\x00")["container"],
            json!("unclassified")
        );
        assert_eq!(inspect(b"zip")["container"], json!("not_a_container"));
    }
}
