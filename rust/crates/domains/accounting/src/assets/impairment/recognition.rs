//! Recognising an impairment loss: the supported shortfall of recoverable amount below carrying amount, at the qualified
//! measurement date. An assessment without accepted recognition evidence is not a posted loss.

use vimbai_common::Money;

pub fn loss(
    carrying: &Money,
    recoverable: &Money,
    recognition_accepted: bool,
) -> Result<Money, String> {
    if !recognition_accepted {
        return Err("The assessment has not been accepted for recognition.".into());
    }
    Ok(carrying.minus(recoverable).max_zero())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_assessment_alone_posts_nothing() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(loss(&money("20"), &money("10"), false).is_err());
        assert_eq!(loss(&money("20"), &money("10"), true).unwrap(), money("10"));
        assert_eq!(
            loss(&money("20"), &money("30"), true).unwrap(),
            Money::zero()
        );
    }
}
