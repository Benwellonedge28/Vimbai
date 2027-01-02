//! Measuring a provision: the approved best estimate with exact amounts and where they came from. The uncertainty is kept;
//! no probability is made up.

use vimbai_common::Money;

pub fn best_estimate(outcomes: &[(Money, Money)]) -> Result<Money, String> {
    let total_weight = outcomes
        .iter()
        .fold(Money::zero(), |sum, (_, weight)| sum.plus(weight));
    if total_weight != Money::from_i64(1) {
        return Err("The outcome weights must be given and come to one; none are invented.".into());
    }
    Ok(outcomes
        .iter()
        .fold(Money::zero(), |sum, (amount, weight)| {
            sum.plus(&amount.times(weight))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_must_be_given() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            best_estimate(&[(money("1000"), money("0.6")), (money("0"), money("0.4"))]).unwrap(),
            money("600")
        );
        assert!(best_estimate(&[(money("1000"), money("0.6"))]).is_err());
    }
}
