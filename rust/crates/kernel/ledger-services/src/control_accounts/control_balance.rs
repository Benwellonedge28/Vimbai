//! What a control account holds at a cut: its opening plus its postings, on its own side, in one currency.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

pub fn holding(opening: &Money, postings: &[(Money, Money)], side: &Side) -> Money {
    postings
        .iter()
        .fold(opening.clone(), |held, (debit, credit)| match side {
            Side::Debit => held.plus(debit).minus(credit),
            Side::Credit => held.plus(credit).minus(debit),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receivable_grows_with_debits_and_a_payable_with_credits() {
        let money = |text: &str| Money::parse(text).unwrap();
        let postings = [(money("10"), money("3"))];
        assert_eq!(holding(&money("1"), &postings, &Side::Debit), money("8"));
        assert_eq!(holding(&money("1"), &postings, &Side::Credit), money("-6"));
    }
}
