//! A shared transaction is verified when every side that committed has its receipt.

pub fn verified(sides: &[(bool, Option<String>)]) -> bool {
    sides
        .iter()
        .all(|(committed, receipt)| !committed || receipt.is_some())
}
