//! The envelope header: the container's magic, format version, envelope edition and which parts it covers.

use serde_json::{json, Value};

use crate::container::format::version::{Version, CURRENT};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub version: Version,
    pub envelope_edition: u32,
    /// Which parts the protection covers: "manifest", "segments".
    pub covers: Vec<String>,
}

impl Header {
    pub fn new(covers: &[&str]) -> Self {
        Header {
            version: CURRENT,
            envelope_edition: 1,
            covers: covers.iter().map(|one| (*one).to_owned()).collect(),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({"major": self.version.major, "minor": self.version.minor, "envelope_edition": self.envelope_edition, "covers": self.covers})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_says_what_is_covered() {
        let header = Header::new(&["manifest", "segments"]);
        assert_eq!(header.to_json()["covers"], json!(["manifest", "segments"]));
    }
}
