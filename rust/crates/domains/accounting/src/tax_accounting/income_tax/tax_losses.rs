//! Tax losses: used, still usable and expired losses, under the authorised rules and the evidence seen.

use vimbai_common::Money;

pub struct Loss {
    pub year: i32,
    pub amount: Money,
    pub used: Money,
}

pub fn usable(
    losses: &[Loss],
    current_year: i32,
    carry_forward_years: Option<i32>,
) -> (Money, Money) {
    let mut usable = Money::zero();
    let mut expired = Money::zero();
    for loss in losses {
        let left = loss.amount.minus(&loss.used);
        match carry_forward_years {
            Some(years) if current_year - loss.year > years => expired = expired.plus(&left),
            _ => usable = usable.plus(&left),
        }
    }
    (usable, expired)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_losses_expire_under_the_rule() {
        let money = |text: &str| Money::parse(text).unwrap();
        let losses = vec![
            Loss {
                year: 2018,
                amount: money("100"),
                used: money("0"),
            },
            Loss {
                year: 2025,
                amount: money("300"),
                used: money("100"),
            },
        ];
        assert_eq!(usable(&losses, 2027, Some(6)), (money("200"), money("100")));
        assert_eq!(usable(&losses, 2027, None), (money("300"), Money::zero()));
    }
}
