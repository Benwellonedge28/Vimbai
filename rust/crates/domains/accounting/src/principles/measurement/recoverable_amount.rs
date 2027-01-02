//! Recoverable amount: the higher of the measures the policy requires (fair value less costs to sell, value in use), all
//! at one cutoff. A missing measure is never taken as zero to make the comparison work.

use vimbai_common::Money;

pub fn recoverable(
    fair_value_less_costs: Option<&Money>,
    value_in_use: Option<&Money>,
) -> Result<Money, String> {
    match (fair_value_less_costs, value_in_use) {
        (Some(a), Some(b)) => Ok(if a.minus(b).is_negative() {
            b.clone()
        } else {
            a.clone()
        }),
        _ => Err("Both measures are needed; a missing one is not zero.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_higher_measure_and_no_invented_zero() {
        let (a, b) = (Money::parse("80").unwrap(), Money::parse("95").unwrap());
        assert_eq!(recoverable(Some(&a), Some(&b)).unwrap(), b);
        assert!(recoverable(Some(&a), None).is_err());
    }
}
