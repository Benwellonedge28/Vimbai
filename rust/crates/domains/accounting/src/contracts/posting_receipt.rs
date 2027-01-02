//! The posting receipt contract: issued by Ledger Services for one original operation. A lost reply is recovered by
//! looking up that operation, and the same receipt comes back every time.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Lookup {
    Receipt(String),
    Unresolved,
}

pub fn lookup(receipts: &BTreeMap<String, String>, operation: &str) -> Lookup {
    receipts
        .get(operation)
        .map_or(Lookup::Unresolved, |receipt| {
            Lookup::Receipt(receipt.clone())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_receipt_comes_back_for_the_original_operation() {
        let receipts = BTreeMap::from([("op-1".to_string(), "J-44".to_string())]);
        assert_eq!(lookup(&receipts, "op-1"), Lookup::Receipt("J-44".into()));
        assert_eq!(lookup(&receipts, "op-1"), lookup(&receipts, "op-1"));
        assert_eq!(lookup(&receipts, "op-2"), Lookup::Unresolved);
    }
}
