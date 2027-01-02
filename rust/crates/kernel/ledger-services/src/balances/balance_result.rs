//! What a balance read answers: a figure checked over every movement, a figure over a read that was cut short, a figure on a basis that
//! does not match what was asked, or nothing known. A checked zero is one of the first.

use vimbai_common::Money;

use crate::balances::balance_basis::Basis;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BalanceResult {
    Verified { amount: Money, basis: Basis },
    Incomplete { read_so_far: Money, basis: Basis },
    IncompatibleBasis { asked: Basis, found: Basis },
    Unknown,
}

impl BalanceResult {
    pub fn amount(&self) -> Option<&Money> {
        match self {
            Self::Verified { amount, .. } => Some(amount),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balances::balance_basis::Measure;

    #[test]
    fn a_checked_zero_has_an_amount_and_a_partial_read_has_none() {
        let basis = Basis {
            measure: Measure::Closing,
            debit_normal: true,
            currency: String::new(),
        };
        assert_eq!(
            BalanceResult::Verified {
                amount: Money::zero(),
                basis: basis.clone()
            }
            .amount(),
            Some(&Money::zero())
        );
        assert_eq!(
            BalanceResult::Incomplete {
                read_so_far: Money::zero(),
                basis
            }
            .amount(),
            None
        );
    }
}
