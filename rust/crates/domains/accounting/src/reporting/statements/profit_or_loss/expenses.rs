//! Expenses for the statement: recognised expenses of the period. Transfers between accounts and an owner's drawings are
//! not expenses.

use vimbai_common::Money;

pub enum Movement {
    Expense,
    Transfer,
    Drawing,
}

pub fn expenses(movements: &[(Movement, Money)]) -> Money {
    movements
        .iter()
        .filter(|(kind, _)| matches!(kind, Movement::Expense))
        .fold(Money::zero(), |sum, (_, amount)| sum.plus(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawings_and_transfers_are_not_expenses() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            expenses(&[
                (Movement::Expense, money("10")),
                (Movement::Drawing, money("50")),
                (Movement::Transfer, money("200"))
            ]),
            money("10")
        );
    }
}
