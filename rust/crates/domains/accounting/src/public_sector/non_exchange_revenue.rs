//! Non-exchange revenue (taxes, grants, donations): an accepted transfer, its conditions and the approved recognition are
//! separate. A USD 12 donation with an unresolved condition is observed, with recognition unknown.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Revenue {
    Recognised(Money),
    ObservedOnly { amount: Money, condition: String },
}

pub fn recognise(amount: &Money, open_condition: Option<&str>) -> Revenue {
    match open_condition {
        Some(condition) => Revenue::ObservedOnly {
            amount: amount.clone(),
            condition: condition.into(),
        },
        None => Revenue::Recognised(amount.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_does_not_settle_a_condition() {
        let twelve = Money::parse("12").unwrap();
        assert_eq!(
            recognise(&twelve, Some("use for library")),
            Revenue::ObservedOnly {
                amount: twelve.clone(),
                condition: "use for library".into()
            }
        );
    }
}
