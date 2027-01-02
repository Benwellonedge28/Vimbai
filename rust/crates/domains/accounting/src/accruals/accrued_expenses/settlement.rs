//! Settling an accrued expense: the bill is matched to the estimate. Only the matched accrual is released, once; the bill
//! stands as the payable; the variance is shown separately. A USD 100 estimate and a USD 120 bill release USD 100 and show
//! USD 20 of variance, and a lost reply does not release it again.

use std::collections::BTreeSet;

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Settlement {
    pub released: Money,
    pub payable: Money,
    pub variance: Money,
}

pub fn settle(
    released: &mut BTreeSet<String>,
    accrual: &str,
    estimate: &Money,
    bill: &Money,
) -> Result<Settlement, String> {
    if !released.insert(accrual.to_owned()) {
        return Err(format!("{accrual} has already been released."));
    }
    Ok(Settlement {
        released: estimate.clone(),
        payable: bill.clone(),
        variance: bill.minus(estimate),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_estimate_is_released_once_and_the_variance_shown() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut released = BTreeSet::new();
        let settlement = settle(&mut released, "acc-1", &money("100"), &money("120")).unwrap();
        assert_eq!(
            settlement,
            Settlement {
                released: money("100"),
                payable: money("120"),
                variance: money("20")
            }
        );
        assert!(settle(&mut released, "acc-1", &money("100"), &money("120")).is_err());
    }
}
