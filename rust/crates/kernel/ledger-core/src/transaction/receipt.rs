//! A store's receipt for an operation: every entry it committed and the position the store gave. A receipt that leaves out an entry the
//! operation made says so; it is not a receipt for the whole.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub operation: String,
    pub entries: Vec<String>,
    pub position: u64,
}

pub fn missing_from(receipt: &Receipt, made: &[String]) -> Vec<String> {
    made.iter()
        .filter(|one| !receipt.entries.contains(one))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_that_misses_an_entry_names_it() {
        let receipt = Receipt {
            operation: "op".into(),
            entries: vec!["e1".into()],
            position: 41,
        };
        assert_eq!(
            missing_from(&receipt, &["e1".into(), "e2".into()]),
            vec!["e2".to_owned()]
        );
        assert!(missing_from(&receipt, &["e1".into()]).is_empty());
    }
}
