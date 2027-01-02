//! The cashbook's bank side: statement arrival, the internal settlement status and the applied ledger result are
//! independent. Each item keeps its owner, currency, period, source link and any unmatched remainder; there is no
//! arbitrary first match.

pub mod adjustments;

use vimbai_common::Money;

pub struct BankItem {
    pub id: String,
    pub amount: Money,
    pub applied: Money,
}

pub fn remainder(item: &BankItem) -> Money {
    item.amount.minus(&item.applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unmatched_remainder_is_kept() {
        let item = BankItem {
            id: "s1".into(),
            amount: Money::parse("30").unwrap(),
            applied: Money::parse("20").unwrap(),
        };
        assert_eq!(remainder(&item), Money::parse("10").unwrap());
    }
}
