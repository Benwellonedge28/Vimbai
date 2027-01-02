//! Variances: a cut is published only when its components reconcile to actual less standard. Showing a variance as
//! favourable does not change its sign. With no baseline the variance is missing, not zero.

pub mod labour;
pub mod material;
pub mod overhead;

use vimbai_common::Money;

pub fn publish(
    actual: &Money,
    standard: Option<&Money>,
    components: &[Money],
) -> Result<Money, String> {
    let standard = standard.ok_or("There is no baseline; the variance is missing, not zero.")?;
    let total = actual.minus(standard);
    let sum = components
        .iter()
        .fold(Money::zero(), |sum, component| sum.plus(component));
    if sum != total {
        return Err("The components do not reconcile to the total variance.".into());
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_must_reconcile() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            publish(
                &money("112"),
                Some(&money("100")),
                &[money("8"), money("4")]
            )
            .unwrap(),
            money("12")
        );
        assert!(publish(&money("112"), Some(&money("100")), &[money("8")]).is_err());
        assert!(publish(&money("112"), None, &[]).is_err());
    }
}
