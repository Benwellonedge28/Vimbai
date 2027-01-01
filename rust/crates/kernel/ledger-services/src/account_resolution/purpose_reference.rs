//! A purpose as a request carries it: its registered id and the version of the catalogue it was taken from, so a later rename in the
//! catalogue never sends an older request somewhere else.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PurposeRef {
    pub id: String,
    pub version: u32,
}

impl PurposeRef {
    pub fn new(id: &str, version: u32) -> Self {
        Self {
            id: id.trim().to_lowercase(),
            version,
        }
    }

    pub fn written(&self) -> String {
        format!("{}@{}", self.id, self.version)
    }

    pub fn read(text: &str) -> Option<Self> {
        let (id, version) = text.rsplit_once('@')?;
        Some(Self::new(id, version.parse().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_purpose_and_its_version_round_trip() {
        let reference = PurposeRef::new("sales", 3);
        assert_eq!(PurposeRef::read(&reference.written()), Some(reference));
        assert_eq!(PurposeRef::read("sales"), None);
    }
}
