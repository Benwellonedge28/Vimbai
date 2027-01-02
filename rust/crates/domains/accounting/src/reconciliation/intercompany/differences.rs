//! Intercompany differences: exchange, cutoff, scope and quantity differences are classed apart. Neither member's ledger is
//! corrected automatically.

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Exchange,
    Cutoff,
    Scope,
    Quantity,
}

pub fn classify(same_currency: bool, same_cut: bool, same_scope: bool) -> Option<Kind> {
    if !same_currency {
        Some(Kind::Exchange)
    } else if !same_cut {
        Some(Kind::Cutoff)
    } else if !same_scope {
        Some(Kind::Scope)
    } else {
        Some(Kind::Quantity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differences_are_classed() {
        assert_eq!(classify(false, true, true), Some(Kind::Exchange));
        assert_eq!(classify(true, false, true), Some(Kind::Cutoff));
        assert_eq!(classify(true, true, true), Some(Kind::Quantity));
    }
}
