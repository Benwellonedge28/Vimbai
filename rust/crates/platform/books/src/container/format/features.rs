//! The features a container declares (chunking, compression, encryption, signatures). A feature this reader does not
//! know, if the container marks it required, stops the read. Declaring a feature is not evidence its parts are present.

use std::collections::BTreeSet;

use crate::errors::BookError;

/// The features this engine reads.
pub const KNOWN: [&str; 4] = [
    "chunks.v1",
    "compression.stored",
    "envelope.v1",
    "signatures.v1",
];

pub fn check(required: &BTreeSet<String>) -> Result<(), BookError> {
    match required
        .iter()
        .find(|feature| !KNOWN.contains(&feature.as_str()))
    {
        Some(feature) => Err(BookError::UnsupportedEdition(format!(
            "This container needs {feature}, which this version does not read."
        ))),
        None => Ok(()),
    }
}

/// Whether a declared feature shows its parts are in the container. It does not; the parts are checked themselves.
pub fn declaration_shows_presence(_feature: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_required_feature_stops_the_read() {
        assert!(check(&["chunks.v1".to_string()].into()).is_ok());
        assert!(check(&["quantum.v9".to_string()].into()).is_err());
        assert!(!declaration_shows_presence("signatures.v1"));
    }
}
