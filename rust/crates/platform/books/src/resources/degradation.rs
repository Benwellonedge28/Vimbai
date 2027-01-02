//! Working in a reduced mode when a device or service cannot do everything. The mode is said plainly, with what is
//! missing; nothing is quietly skipped.

use serde_json::{json, Value};

pub fn mode(unavailable: &[&str]) -> Value {
    if unavailable.is_empty() {
        json!({"mode": "full"})
    } else {
        json!({"mode": "reduced", "unavailable": unavailable})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reduced_mode_names_what_is_missing() {
        assert_eq!(mode(&[])["mode"], json!("full"));
        assert_eq!(
            mode(&["attachments"])["unavailable"],
            json!(["attachments"])
        );
    }
}
