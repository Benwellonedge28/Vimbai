//! Expenses: a decrease in the result, kept apart from an owner's distribution, the settlement of a liability, and
//! spending that is capitalised. Paying an existing liability makes no second expense.

use super::Element;

pub fn classify(
    consumed: bool,
    settles_recognised_liability: bool,
    distribution: bool,
    asset_criteria: bool,
) -> Option<Element> {
    if settles_recognised_liability {
        return Some(Element::LiabilitySettlement);
    }
    match (consumed, distribution, asset_criteria) {
        (_, true, _) => Some(Element::OwnerDistribution),
        (_, false, true) => Some(Element::Capitalised),
        (true, false, false) => Some(Element::Expense),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settling_a_liability_is_not_another_expense() {
        assert_eq!(
            classify(true, true, false, false),
            Some(Element::LiabilitySettlement)
        );
        assert_eq!(classify(true, false, false, false), Some(Element::Expense));
        assert_eq!(
            classify(false, false, true, false),
            Some(Element::OwnerDistribution)
        );
        assert_eq!(classify(false, false, false, false), None);
    }
}
