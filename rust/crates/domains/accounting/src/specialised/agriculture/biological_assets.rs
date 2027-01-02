//! Biological assets: measured growth and change are kept apart from harvest and from the physical evidence of control.

use vimbai_common::Money;

pub struct Movement {
    pub transformation: Money,
    pub harvested: Money,
}

pub fn closing(
    opening: &Money,
    movement: &Movement,
    control_evidence: bool,
) -> Result<Money, String> {
    if !control_evidence {
        return Err("There is no evidence that the Book controls these assets.".into());
    }
    Ok(opening
        .plus(&movement.transformation)
        .minus(&movement.harvested))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_and_harvest_are_separate_movements() {
        let money = |text: &str| Money::parse(text).unwrap();
        let movement = Movement {
            transformation: money("120"),
            harvested: money("400"),
        };
        assert_eq!(
            closing(&money("1000"), &movement, true).unwrap(),
            money("720")
        );
        assert!(closing(&money("1000"), &movement, false).is_err());
    }
}
