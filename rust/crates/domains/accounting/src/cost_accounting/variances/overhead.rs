//! Overhead variances: spending and absorption (volume) effects, on an explicit activity base. Zero activity is a measured
//! zero; missing activity is unknown.

use vimbai_common::Money;

pub fn split(
    actual: &Money,
    budget: &Money,
    rate: &Money,
    activity: Option<&Money>,
) -> Result<(Money, Money), String> {
    let activity = activity.ok_or("The activity base is missing.")?;
    let absorbed = rate.times(activity);
    Ok((actual.minus(budget), budget.minus(&absorbed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_volume_is_not_missing_volume() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            split(
                &money("110"),
                &money("100"),
                &money("5"),
                Some(&Money::zero())
            )
            .unwrap(),
            (money("10"), money("100"))
        );
        assert!(split(&money("110"), &money("100"), &money("5"), None).is_err());
    }
}
