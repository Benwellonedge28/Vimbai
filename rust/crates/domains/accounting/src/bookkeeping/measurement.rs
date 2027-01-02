//! Measurement in bookkeeping: exact amounts and the policy revision from qualified snapshots. An explicit zero is not the
//! same as missing evidence.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Amount {
    Measured { amount: Money, policy_revision: u32 },
    Missing,
}

pub fn measure(snapshot: Option<&Money>, policy_revision: u32) -> Amount {
    snapshot.map_or(Amount::Missing, |amount| Amount::Measured {
        amount: amount.clone(),
        policy_revision,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_measured_missing_is_not() {
        assert_eq!(
            measure(Some(&Money::zero()), 2),
            Amount::Measured {
                amount: Money::zero(),
                policy_revision: 2
            }
        );
        assert_eq!(measure(None, 2), Amount::Missing);
    }
}
