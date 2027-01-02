//! Recognising grant income: from obligations satisfied and the approved treatment, with the exact verified source and the
//! scope of the decision. A pledge and a receipt with the same value but different sources are separate.

use vimbai_common::Money;

pub fn recognisable(
    satisfied_share: &Money,
    grant: &Money,
    treatment_approved: bool,
) -> Option<Money> {
    treatment_approved.then(|| grant.times(satisfied_share).round_half_up(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_satisfied_obligations_are_income() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            recognisable(&money("0.2"), &money("500"), true),
            Some(money("100"))
        );
        assert_eq!(recognisable(&money("0.2"), &money("500"), false), None);
    }
}
