//! Recognising accrued income: debit accrued income and credit revenue only for approved performance evidence that has not
//! already been recognised.

use vimbai_common::Money;

pub fn recognise(
    performance_evidence: Option<&Money>,
    already_recognised: &Money,
) -> Option<Money> {
    let evidence = performance_evidence?;
    let new = evidence.minus(already_recognised);
    (!new.is_negative() && !new.is_zero()).then_some(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_performance_is_recognised() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            recognise(Some(&money("300")), &money("200")),
            Some(money("100"))
        );
        assert_eq!(recognise(Some(&money("200")), &money("200")), None);
        assert_eq!(recognise(None, &Money::zero()), None);
    }
}
