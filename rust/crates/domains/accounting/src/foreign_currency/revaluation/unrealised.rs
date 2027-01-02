//! Unrealised differences: a remeasurement difference on a balance still open is disclosed as unrealised, separate from
//! differences realised on settlement.

use vimbai_common::Money;

pub struct FxDifferences {
    pub unrealised: Money,
    pub realised: Money,
}

pub fn split(remeasurements_on_open: &[Money], settlements: &[Money]) -> FxDifferences {
    let add = |items: &[Money]| items.iter().fold(Money::zero(), |sum, item| sum.plus(item));
    FxDifferences {
        unrealised: add(remeasurements_on_open),
        realised: add(settlements),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn realised_and_unrealised_are_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let split = split(&[money("9")], &[money("4")]);
        assert_eq!((split.unrealised, split.realised), (money("9"), money("4")));
    }
}
