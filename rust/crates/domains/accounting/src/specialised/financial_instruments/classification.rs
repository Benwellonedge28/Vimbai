//! Classification: from the instrument's terms and the documented purpose for holding it, under the configured policy.
//! What the instrument is called does not decide.

#[derive(Debug, PartialEq, Eq)]
pub enum Class {
    AmortisedCost,
    FairValueThroughOtherIncome,
    FairValueThroughProfit,
}

pub fn classify(
    solely_principal_and_interest: bool,
    held_to_collect: bool,
    held_to_collect_and_sell: bool,
    _label: &str,
) -> Class {
    match (
        solely_principal_and_interest,
        held_to_collect,
        held_to_collect_and_sell,
    ) {
        (true, true, _) => Class::AmortisedCost,
        (true, false, true) => Class::FairValueThroughOtherIncome,
        _ => Class::FairValueThroughProfit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terms_and_purpose_decide_not_the_label() {
        assert_eq!(
            classify(true, true, false, "trading bond"),
            Class::AmortisedCost
        );
        assert_eq!(
            classify(false, true, false, "savings note"),
            Class::FairValueThroughProfit
        );
    }
}
