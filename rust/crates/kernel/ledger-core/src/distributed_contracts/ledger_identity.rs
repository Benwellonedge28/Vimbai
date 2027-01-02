//! A ledger keeps its identity wherever it runs. Moving it to another server or device changes where it is, not what it is; each record
//! keeps the place it was written.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Located {
    pub ledger: String,
    pub topology: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ledger_moved_between_places_is_one_ledger_and_its_records_keep_where_they_were_written() {
        let before = Located {
            ledger: "L".into(),
            topology: "T1".into(),
        };
        let after = Located {
            ledger: "L".into(),
            topology: "T2".into(),
        };
        assert_eq!(before.ledger, after.ledger);
        assert_ne!(before.topology, after.topology);
    }
}
