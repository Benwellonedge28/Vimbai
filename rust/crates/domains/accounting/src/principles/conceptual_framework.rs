//! The conceptual framework's elements: resources, obligations, equity, income and expenses, and the reporting entity.
//! Each concept names the evidence that qualifies it. Classifying is not recognising, and the concepts never override
//! the standard a Book has selected.

pub mod economic_resources;
pub mod equity;
pub mod expenses;
pub mod income;
pub mod obligations;
pub mod reporting_entity;

/// What a flow of money turned out to be, from its origin evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Income,
    OwnerContribution,
    Borrowing,
    Expense,
    OwnerDistribution,
    LiabilitySettlement,
    Capitalised,
}

/// The evidence roles each element needs before it qualifies.
pub fn required_evidence(element: Element) -> &'static [&'static str] {
    match element {
        Element::Income => &["performance"],
        Element::OwnerContribution => &["owner"],
        Element::Borrowing => &["loan_agreement"],
        Element::Expense => &["consumption"],
        Element::OwnerDistribution => &["owner", "resolution"],
        Element::LiabilitySettlement => &["liability"],
        Element::Capitalised => &["asset_criteria"],
    }
}

#[cfg(test)]
mod tests {
    use super::super::{scope, Qualification};
    use super::*;

    #[test]
    fn the_same_amount_means_different_things() {
        let contribution = scope(&["owner"]).qualify(required_evidence(Element::OwnerContribution));
        let fee = scope(&["performance"]).qualify(required_evidence(Element::Income));
        assert!(contribution.proceeds() && fee.proceeds());
        let unproven = scope(&[]).qualify(required_evidence(Element::OwnerContribution));
        assert_eq!(
            unproven.qualification,
            Qualification::PendingEvidence(vec!["owner".into()])
        );
    }
}
