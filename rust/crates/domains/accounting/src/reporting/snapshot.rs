//! Report snapshots: the cut, the inputs and the reporting policy are frozen when a report is approved. A journal posted
//! later cannot change a report already approved; it shows in the next snapshot.

use std::collections::BTreeMap;

use super::Cut;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub cut: Cut,
    pub inputs: BTreeMap<String, String>,
    pub approved: bool,
}

impl Snapshot {
    pub fn add_input(&mut self, id: &str, digest: &str) -> Result<(), String> {
        if self.approved {
            return Err("An approved snapshot does not change; take a new one.".into());
        }
        self.inputs.insert(id.to_owned(), digest.to_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approved_snapshot_is_frozen() {
        let mut snapshot = Snapshot {
            cut: Cut::new("book-b", "2027-01-31"),
            inputs: BTreeMap::new(),
            approved: false,
        };
        snapshot.add_input("journal-1", "h1").unwrap();
        snapshot.approved = true;
        assert!(snapshot.add_input("journal-2", "h2").is_err());
        assert_eq!(snapshot.inputs.len(), 1);
    }
}
