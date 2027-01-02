//! Amortised cost: the authorised effective rate and the agreed cash flows roll the amount forward, interval by exact
//! interval. A nominal rate is never silently used instead, and a payment that has not been evidenced is not assumed.

use vimbai_common::Money;

/// One interval: opening plus interest at the effective rate, less the payment actually evidenced.
pub fn roll_forward(
    opening: &Money,
    effective_rate: Option<&Money>,
    evidenced_payment: Option<&Money>,
) -> Result<Money, String> {
    let rate = effective_rate.ok_or("The effective rate has not been authorised.")?;
    let interest = opening.times(rate).round_half_up(6);
    let paid = evidenced_payment.cloned().unwrap_or_else(Money::zero);
    Ok(opening.plus(&interest).minus(&paid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absent_payment_is_not_assumed() {
        let opening = Money::parse("1000").unwrap();
        let rate = Money::parse("0.01").unwrap();
        assert_eq!(
            roll_forward(&opening, Some(&rate), None).unwrap(),
            Money::parse("1010").unwrap()
        );
        assert_eq!(
            roll_forward(&opening, Some(&rate), Some(&Money::parse("110").unwrap())).unwrap(),
            Money::parse("900").unwrap()
        );
        assert!(roll_forward(&opening, None, None).is_err());
    }
}
