//! Where a result came from: the source that owns it, the edition of that source that was read, when the source says it observed
//! the fact and when the service captured it. The two times are different facts and are kept apart.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Provenance {
    /// The owner of the source, such as `journal` or `bank statement`.
    pub source: String,
    /// The edition of the source that was read.
    pub edition: u64,
    /// When the source says the fact was observed, as it wrote it.
    pub observed: String,
    /// When this service read it, as it wrote it.
    pub captured: String,
}

impl Provenance {
    /// A source read now: observed and captured on the same day.
    pub fn read(source: &str, edition: u64, day: &str) -> Self {
        Self::captured(source, edition, day, day)
    }

    pub fn captured(source: &str, edition: u64, observed: &str, captured: &str) -> Self {
        Self {
            source: source.to_owned(),
            edition,
            observed: observed.to_owned(),
            captured: captured.to_owned(),
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "source": self.source, "edition": self.edition,
            "observed": self.observed, "captured": self.captured,
        })
    }

    pub fn from_json(value: &serde_json::Value) -> Option<Self> {
        Some(Self {
            source: value.get("source")?.as_str()?.to_owned(),
            edition: value.get("edition")?.as_u64()?,
            observed: value.get("observed")?.as_str()?.to_owned(),
            captured: value.get("captured")?.as_str()?.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_dates_and_the_edition_survive_being_written_and_read() {
        let provenance = Provenance::captured("S", 1, "2027-01-02", "2027-01-06");
        let back = Provenance::from_json(&provenance.to_json()).expect("read back");
        assert_eq!(back, provenance);
        assert_ne!(back.observed, back.captured);
    }
}
