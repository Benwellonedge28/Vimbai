//! The statement of changes in equity: opening balance and exact movements at one compatible cut. Evidence from the legal
//! owner is reconciled separately.

use vimbai_common::Money;

pub fn closing(opening: &Money, movements: &[(&str, Money)]) -> Money {
    movements
        .iter()
        .fold(opening.clone(), |sum, (_, amount)| sum.plus(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_is_opening_plus_movements() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            closing(
                &money("1700"),
                &[("profit", money("300")), ("dividend", money("-100"))]
            ),
            money("1900")
        );
    }
}
