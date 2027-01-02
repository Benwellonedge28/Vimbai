//! Rounding happens only where a policy says, in the way it says, and what is rounded away is kept as a residual to be posted. An entry
//! is never rounded just to make it balance.

use vimbai_common::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    HalfUp,
    /// Toward zero.
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundingPolicy {
    pub places: i64,
    pub mode: Mode,
}

/// The rounded amount and what was rounded away; the two always add back to the amount.
pub fn round_with_residual(amount: &Money, policy: RoundingPolicy) -> (Money, Money) {
    let rounded = match policy.mode {
        Mode::HalfUp => amount.round_half_up(policy.places),
        Mode::Down => {
            let shift = Money::parse(&format!("1{}", "0".repeat(policy.places.max(0) as usize)))
                .unwrap_or_else(|_| Money::from_i64(1));
            amount.times(&shift).truncate().over(&shift)
        }
    };
    let residual = amount.minus(&rounded);
    (rounded, residual)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_rounded_away_is_kept_and_adds_back_to_the_whole() {
        let amount = Money::parse("10.125").unwrap();
        let (rounded, residual) = round_with_residual(
            &amount,
            RoundingPolicy {
                places: 2,
                mode: Mode::HalfUp,
            },
        );
        assert_eq!(rounded, Money::parse("10.13").unwrap());
        assert_eq!(rounded.plus(&residual), amount);
        let (down, rest) = round_with_residual(
            &amount,
            RoundingPolicy {
                places: 2,
                mode: Mode::Down,
            },
        );
        assert_eq!(down, Money::parse("10.12").unwrap());
        assert_eq!(down.plus(&rest), amount);
    }
}
