//! The lease liability: the present value of the supported payment schedule at the approved rate. Evidence of payments
//! made is kept independently of the schedule.

use vimbai_common::Money;

/// Present value of end-of-period payments at a per-period rate.
pub fn initial(payments: &[Money], rate_per_period: &Money) -> Money {
    let factor = Money::from_i64(1).plus(rate_per_period);
    let mut total = Money::zero();
    for (index, payment) in payments.iter().enumerate() {
        total = total.plus(&payment.over(&factor.pow(index as u32 + 1)));
    }
    total.round_half_up(6)
}

/// One period: interest added, the evidenced payment taken off.
pub fn roll(opening: &Money, rate_per_period: &Money, paid: Option<&Money>) -> Money {
    opening
        .plus(&opening.times(rate_per_period).round_half_up(6))
        .minus(paid.unwrap_or(&Money::zero()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_liability_discounts_and_unwinds() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(initial(&[money("110")], &money("0.1")), money("100"));
        assert_eq!(
            roll(&money("100"), &money("0.1"), Some(&money("110"))),
            Money::zero()
        );
        assert_eq!(roll(&money("100"), &money("0.1"), None), money("110"));
    }
}
