//! Cash intercompany matching: reciprocal cash movements are matched by the members' identities and references, never by
//! amount alone.

pub use crate::reconciliation::intercompany::matching::{reciprocal, Side};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reciprocal_cash_movements_match() {
        let side = |book: &str, counterparty: &str| Side {
            book: book.into(),
            counterparty: counterparty.into(),
            reference: "tx-5".into(),
            currency: "USD".into(),
            cut: "2027-01-31".into(),
        };
        assert!(reciprocal(&side("a", "b"), &side("b", "a"), true));
    }
}
