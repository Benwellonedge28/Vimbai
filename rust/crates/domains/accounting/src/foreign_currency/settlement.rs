//! Foreign currency settlement: a verified settlement is applied explicitly to an exposure. Converting currency is not a
//! payment.

pub mod full;
pub mod partial;
pub mod realised;

#[cfg(test)]
mod tests {
    use super::super::recognition::initial::recognise;
    use super::partial::{apply, Applications};
    use vimbai_common::Money;

    #[test]
    fn eur_40_at_1_20_gains_usd_4_and_leaves_eur_60_at_usd_66() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut exposure = recognise(&money("100"), "EUR", &money("1.10"), "q-1");
        let mut applied = Applications::default();
        let result = apply(
            &mut exposure,
            &mut applied,
            "app-1",
            &money("40"),
            &money("1.20"),
            true,
        )
        .unwrap();
        assert_eq!(
            (
                result.consideration.clone(),
                result.carrying_portion.clone(),
                result.realised.clone()
            ),
            (money("48"), money("44"), money("4"))
        );
        assert_eq!(
            (exposure.original.clone(), exposure.functional.clone()),
            (money("60"), money("66"))
        );
        assert!(apply(
            &mut exposure,
            &mut applied,
            "app-1",
            &money("40"),
            &money("1.20"),
            true
        )
        .is_err());
        assert_eq!(exposure.original, money("60"));
    }
}
