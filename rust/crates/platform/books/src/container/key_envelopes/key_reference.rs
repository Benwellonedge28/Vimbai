//! A reference to key material the key owner holds: never the material itself.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyReference {
    pub owner: String,
    pub reference: String,
    pub edition: u32,
}

/// Whether a value looks like a reference rather than raw key bytes. Raw material is never written into a container.
pub fn is_reference(value: &str) -> bool {
    value.starts_with("keyref:") && value.len() < 200
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_references_are_carried() {
        assert!(is_reference("keyref:security:book-b:v3"));
        assert!(!is_reference("MIIEvQIBADANBgkqhkiG9w0BAQEFAASC"));
    }
}
