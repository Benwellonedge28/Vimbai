//! Payroll adjustments: the approved exact difference against the original run and its effect. Lines in a closed period
//! are never rewritten.

use vimbai_common::Money;

pub struct Adjustment {
    pub against_run: String,
    pub delta: Money,
}

pub fn adjust(run: &str, original: &Money, approved: &Money) -> Option<Adjustment> {
    let delta = approved.minus(original);
    (!delta.is_zero()).then(|| Adjustment {
        against_run: run.into(),
        delta,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extra_two_hours_are_a_separate_twenty() {
        let money = |text: &str| Money::parse(text).unwrap();
        let original = money("24").times(&money("10"));
        let approved = money("26").times(&money("10"));
        let adjustment = adjust("run-1", &original, &approved).unwrap();
        assert_eq!(
            (original, adjustment.delta, adjustment.against_run),
            (money("240"), money("20"), "run-1".to_string())
        );
    }
}
