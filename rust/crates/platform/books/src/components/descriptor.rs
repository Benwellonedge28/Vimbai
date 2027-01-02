//! A component's descriptor: its id, the schema versions it reads and the one it writes, and the profiles it suits.

use crate::foundation::book_type::BookTypeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentDescriptor {
    pub id: String,
    pub reads: Vec<u32>,
    pub writes: u32,
    pub suits: Vec<BookTypeId>,
    pub needs: Vec<String>,
}

impl ComponentDescriptor {
    /// Whether the component can read data at `version`.
    pub fn reads_version(&self, version: u32) -> bool {
        self.reads.contains(&version)
    }
}

#[cfg(test)]
pub(crate) fn ledger() -> ComponentDescriptor {
    ComponentDescriptor {
        id: "ledger".into(),
        reads: vec![1, 2],
        writes: 2,
        suits: BookTypeId::ALL.to_vec(),
        needs: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_descriptor_says_what_it_reads_and_writes() {
        let ledger = ledger();
        assert!(ledger.reads_version(1));
        assert!(!ledger.reads_version(3));
        assert_eq!(ledger.writes, 2);
    }
}
