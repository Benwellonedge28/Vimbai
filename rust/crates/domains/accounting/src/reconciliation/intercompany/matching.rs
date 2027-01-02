//! Intercompany matching: reciprocal identities across both Books' cuts, on an equivalent currency basis and a recorded
//! relationship. The amount alone never matches.

pub struct Side {
    pub book: String,
    pub counterparty: String,
    pub reference: String,
    pub currency: String,
    pub cut: String,
}

pub fn reciprocal(a: &Side, b: &Side, relationship_recorded: bool) -> bool {
    relationship_recorded
        && a.book == b.counterparty
        && b.book == a.counterparty
        && a.reference == b.reference
        && a.currency == b.currency
        && a.cut == b.cut
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(book: &str, counterparty: &str) -> Side {
        Side {
            book: book.into(),
            counterparty: counterparty.into(),
            reference: "inv-1".into(),
            currency: "USD".into(),
            cut: "2027-01-31".into(),
        }
    }

    #[test]
    fn reciprocity_needs_the_relationship() {
        assert!(reciprocal(&side("a", "b"), &side("b", "a"), true));
        assert!(!reciprocal(&side("a", "b"), &side("b", "a"), false));
        assert!(!reciprocal(&side("a", "b"), &side("c", "a"), true));
    }
}
