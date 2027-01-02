//! Income: an increase in the result, kept apart from an owner's contribution and from borrowing. Money arriving at the
//! bank is not income by itself.

use super::Element;

pub fn classify(performance: bool, owner: bool, loan: bool) -> Option<Element> {
    match (performance, owner, loan) {
        (true, false, false) => Some(Element::Income),
        (false, true, false) => Some(Element::OwnerContribution),
        (false, false, true) => Some(Element::Borrowing),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bank_receipt_alone_is_not_income() {
        assert_eq!(classify(false, false, false), None);
        assert_eq!(classify(true, false, false), Some(Element::Income));
        assert_eq!(
            classify(false, true, false),
            Some(Element::OwnerContribution)
        );
        assert_eq!(classify(true, true, false), None);
    }
}
