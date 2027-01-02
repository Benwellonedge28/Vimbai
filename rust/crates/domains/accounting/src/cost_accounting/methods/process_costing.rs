//! Process costing: equivalent units from approved completion fractions, with opening, input, transferred and ending cost
//! reconciling.

use vimbai_common::Money;

pub fn equivalent_units(completed: &Money, ending_units: &Money, ending_fraction: &Money) -> Money {
    completed.plus(&ending_units.times(ending_fraction))
}

pub fn reconciles(opening: &Money, input: &Money, transferred: &Money, ending: &Money) -> bool {
    opening.plus(input) == transferred.plus(ending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_in_equal_costs_out() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            equivalent_units(&money("800"), &money("200"), &money("0.5")),
            money("900")
        );
        assert!(reconciles(
            &money("100"),
            &money("800"),
            &money("720"),
            &money("180")
        ));
    }
}
