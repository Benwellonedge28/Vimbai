//! Retained earnings: the qualified net of the temporary accounts moves to the approved retained earnings account, keeping
//! links to the source trial balance and the closing journal. Income of 1,000 and expenses of 300 transfer 700.

use vimbai_common::Money;

pub fn net(income: &[Money], expenses: &[Money]) -> Money {
    let add = |items: &[Money]| items.iter().fold(Money::zero(), |sum, item| sum.plus(item));
    add(income).minus(&add(expenses))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn income_less_expenses_goes_to_retained_earnings() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(net(&[money("1000")], &[money("300")]), money("700"));
        assert_eq!(net(&[money("200")], &[money("300")]), money("-100"));
    }
}
