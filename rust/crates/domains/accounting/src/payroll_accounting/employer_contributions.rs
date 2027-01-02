//! Employer contributions: the employer's expense and liability, from approved facts. They are not read off the employee's
//! net pay.

use vimbai_common::Money;

pub fn contribution(base: &Money, approved_rate: Option<&Money>) -> Option<Money> {
    approved_rate.map(|rate| base.times(rate).round_half_up(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contribution_needs_an_approved_rate() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            contribution(&money("240"), Some(&money("0.045"))),
            Some(money("10.8"))
        );
        assert_eq!(contribution(&money("240"), None), None);
    }
}
