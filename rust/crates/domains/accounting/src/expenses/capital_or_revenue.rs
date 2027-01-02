//! Capital or revenue: what is consumed now is an expense; a capital candidate goes to the Assets policy to qualify. The
//! same amount is never recognised twice: a USD 120 charge with USD 90 of future benefit expenses USD 30.

use vimbai_common::Money;

pub fn split(charge: &Money, future_benefit: &Money) -> Result<(Money, Money), String> {
    let expense = charge.minus(future_benefit);
    if expense.is_negative() {
        return Err("The future benefit is more than the charge.".into());
    }
    Ok((expense, future_benefit.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_both_expense_and_asset() {
        let money = |text: &str| Money::parse(text).unwrap();
        let (expense, capital) = split(&money("120"), &money("90")).unwrap();
        assert_eq!(
            (expense.clone(), capital.clone()),
            (money("30"), money("90"))
        );
        assert_eq!(expense.plus(&capital), money("120"));
    }
}
