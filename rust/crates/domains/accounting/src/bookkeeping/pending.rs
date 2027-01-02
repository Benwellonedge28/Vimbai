//! Pending bookkeeping: evidence still unresolved and submissions whose outcome is unclear, each under the original
//! transaction id and the revision expected.

pub struct Pending<'a> {
    pub transaction: &'a str,
    pub expected_revision: u32,
    pub reason: &'a str,
}

pub fn for_transaction<'a>(items: &'a [Pending<'a>], transaction: &str) -> Vec<&'a Pending<'a>> {
    items
        .iter()
        .filter(|item| item.transaction == transaction)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_items_stay_with_their_transaction() {
        let items = [
            Pending {
                transaction: "tx-1",
                expected_revision: 2,
                reason: "submission unclear",
            },
            Pending {
                transaction: "tx-2",
                expected_revision: 1,
                reason: "receipt",
            },
        ];
        assert_eq!(for_transaction(&items, "tx-1").len(), 1);
    }
}
