//! Reconciling a subsidiary journal with the ledger: by the original effect id, amount, currency and as-of cut.

use vimbai_common::Money;

pub struct Row<'a> {
    pub effect: &'a str,
    pub amount: Money,
    pub currency: &'a str,
    pub cut: u64,
}

pub fn matches(subsidiary: &Row, ledger: &Row) -> bool {
    subsidiary.effect == ledger.effect
        && subsidiary.amount == ledger.amount
        && subsidiary.currency == ledger.currency
        && ledger.cut <= subsidiary.cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_must_agree() {
        let row = |currency| Row {
            effect: "e-1",
            amount: Money::parse("10").unwrap(),
            currency,
            cut: 5,
        };
        assert!(matches(&row("USD"), &row("USD")));
        assert!(!matches(&row("USD"), &row("ZAR")));
    }
}
