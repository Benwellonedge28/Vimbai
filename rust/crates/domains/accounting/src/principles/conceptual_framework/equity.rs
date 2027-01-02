//! Equity: the residual interest, measured as recognised assets less recognised liabilities. Who owns the equity is
//! kept as its own evidence, and being an owner never grants access to the Book.

use vimbai_common::Money;

pub fn residual(assets: &Money, liabilities: &Money) -> Money {
    assets.minus(liabilities)
}

/// Ownership says nothing about permissions; access is decided elsewhere.
pub fn grants_access(_owner_share: &Money) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equity_is_what_is_left() {
        assert_eq!(
            residual(&Money::parse("900").unwrap(), &Money::parse("400").unwrap()),
            Money::parse("500").unwrap()
        );
        assert!(!grants_access(&Money::parse("1").unwrap()));
    }
}
