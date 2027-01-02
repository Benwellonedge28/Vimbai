//! Recoverability of tax: needs the owner's approved eligibility evidence. Without proof the tax is neither fully
//! recoverable nor proven to be zero, and a later unresolved review does not replace the earlier one's history.

#[derive(Debug, PartialEq, Eq)]
pub enum Recoverable {
    Approved { review_edition: String },
    Unproven,
}

pub fn recoverable(reviews: &[(&str, bool)]) -> Recoverable {
    reviews.iter().rev().find(|(_, resolved)| *resolved).map_or(
        Recoverable::Unproven,
        |(edition, _)| Recoverable::Approved {
            review_edition: (*edition).into(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unresolved_review_keeps_the_last_resolved_one() {
        assert_eq!(
            recoverable(&[("V1", true), ("V2", false)]),
            Recoverable::Approved {
                review_edition: "V1".into()
            }
        );
        assert_eq!(recoverable(&[]), Recoverable::Unproven);
    }
}
