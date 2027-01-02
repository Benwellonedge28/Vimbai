//! An adjustment: an additive change with its reason and the fact it adjusts. It never rewrites the original.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjustment {
    pub adjusts: String,
    pub delta: String,
    pub reason: String,
}

pub fn adjusted(original: &str, adjustment: &Adjustment) -> Result<Money, String> {
    if adjustment.reason.trim().is_empty() {
        return Err("An adjustment says why.".into());
    }
    let original = Money::parse(original).map_err(|error| error.to_string())?;
    let delta = Money::parse(&adjustment.delta).map_err(|error| error.to_string())?;
    Ok(original.plus(&delta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adjustment_adds_and_keeps_the_original() {
        let adjustment = Adjustment {
            adjusts: "fact-1".into(),
            delta: "-5.00".into(),
            reason: "discount".into(),
        };
        let original = "25.00".to_string();
        assert_eq!(
            adjusted(&original, &adjustment).unwrap(),
            Money::parse("20.00").unwrap()
        );
        assert_eq!(original, "25.00");
        assert!(adjusted(
            "1",
            &Adjustment {
                reason: "".into(),
                ..adjustment
            }
        )
        .is_err());
    }
}
