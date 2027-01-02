//! Write-downs: only the approved, measured shortfall is recognised, as its own linked effect. The historic cost stays.

use vimbai_common::Money;

pub fn write_down(cost: &Money, nrv: &Money, approved: bool) -> Option<Money> {
    let shortfall = cost.minus(nrv);
    (approved && !shortfall.is_negative() && !shortfall.is_zero()).then_some(shortfall)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_approved_shortfall_is_written_down() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            write_down(&money("100"), &money("80"), true),
            Some(money("20"))
        );
        assert_eq!(write_down(&money("100"), &money("80"), false), None);
        assert_eq!(write_down(&money("100"), &money("120"), true), None);
    }
}
