//! Equity recognition: contributions, distributions, retained results and reserves are kept apart on qualified facts,
//! and none of them implies a permission in the Book.

#[derive(Debug, PartialEq, Eq)]
pub enum EquityMovement {
    Contribution,
    Distribution,
    RetainedResult,
    Reserve,
}

pub fn classify(kind: &str) -> Option<EquityMovement> {
    match kind {
        "contribution" => Some(EquityMovement::Contribution),
        "distribution" => Some(EquityMovement::Distribution),
        "result" => Some(EquityMovement::RetainedResult),
        "reserve" => Some(EquityMovement::Reserve),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equity_movements_are_told_apart() {
        assert_eq!(classify("distribution"), Some(EquityMovement::Distribution));
        assert_eq!(classify("admin"), None);
    }
}
