//! The seven templates older clients rendered, rendered as before, each marked as the older form and not ready until its amount is
//! given.

use serde_json::Value;

pub fn rendered(entry_type: &str) -> Option<(Value, &'static str)> {
    crate::double_entry::journal_template(entry_type)
        .ok()
        .map(|body| (body, super::QUALIFICATION))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_template_is_rendered_and_marked() {
        let (body, label) = rendered("depreciation").expect("a template");
        assert_eq!(label, "compatibility");
        assert_eq!(body["entries"].as_array().unwrap().len(), 2);
        assert!(rendered("teleport").is_none());
    }
}
