//! Estimates: an approved estimate carries its assumptions, its uncertainty range, its revision and the facts behind it.
//! An estimate declared as zero is different from no estimate.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub value: Money,
    pub low: Money,
    pub high: Money,
    pub assumptions: Vec<String>,
    pub revision: u32,
}

pub fn accept(estimate: Option<&Estimate>) -> Result<&Estimate, String> {
    let estimate = estimate.ok_or("There is no estimate.")?;
    if estimate.assumptions.is_empty() {
        return Err("An estimate states its assumptions.".into());
    }
    if estimate.value.minus(&estimate.low).is_negative()
        || estimate.high.minus(&estimate.value).is_negative()
    {
        return Err("The estimate lies outside its own range.".into());
    }
    Ok(estimate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_declared_zero_is_not_an_absent_estimate() {
        let zero = Estimate {
            value: Money::zero(),
            low: Money::zero(),
            high: Money::parse("10").unwrap(),
            assumptions: vec!["no claims".into()],
            revision: 1,
        };
        assert_eq!(accept(Some(&zero)).unwrap().value, Money::zero());
        assert!(accept(None).is_err());
        assert!(accept(Some(&Estimate {
            assumptions: vec![],
            ..zero
        }))
        .is_err());
    }
}
