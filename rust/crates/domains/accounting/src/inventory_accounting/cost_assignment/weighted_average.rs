//! Weighted average: Costing's population, basis and cut are pinned; movements that do not match are left out.

use vimbai_common::Money;

pub fn average(movements: &[(Money, Money, bool)], places: i64) -> Option<Money> {
    let (units, value) = movements.iter().filter(|(_, _, matched)| *matched).fold(
        (Money::zero(), Money::zero()),
        |(units, value), (quantity, cost, _)| (units.plus(quantity), value.plus(cost)),
    );
    (!units.is_zero()).then(|| value.over(&units).round_half_up(places))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmatched_movements_are_left_out() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            average(
                &[
                    (money("2"), money("20"), true),
                    (money("2"), money("28"), true),
                    (money("9"), money("1"), false)
                ],
                2
            ),
            Some(money("12"))
        );
        assert_eq!(average(&[], 2), None);
    }
}
