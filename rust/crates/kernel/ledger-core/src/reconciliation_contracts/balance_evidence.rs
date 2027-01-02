//! Two balances are compared only when they are for the same point, the same currency and the same basis. Otherwise the comparison says
//! which of the three differs and gives no difference.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceEvidence {
    pub cut: u64,
    pub currency: String,
    pub basis: String,
    pub amount: vimbai_common::Money,
}

pub fn comparable(a: &BalanceEvidence, b: &BalanceEvidence) -> Result<(), &'static str> {
    if a.cut != b.cut {
        return Err("the balances are for different points");
    }
    if a.currency != b.currency {
        return Err("the balances are in different currencies");
    }
    if a.basis != b.basis {
        return Err("the balances are measured on different bases");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn balances_at_two_points_are_not_compared() {
        let at = |cut| BalanceEvidence {
            cut,
            currency: "USD".into(),
            basis: "ledger".into(),
            amount: Money::parse("10").unwrap(),
        };
        assert!(comparable(&at(4), &at(4)).is_ok());
        assert_eq!(
            comparable(&at(4), &at(5)),
            Err("the balances are for different points")
        );
    }
}
