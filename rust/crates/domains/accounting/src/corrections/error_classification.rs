//! Classifying a correction: an error, a changed estimate, a policy change or a new event, decided from evidence. Anything
//! unclear goes to review.

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Error,
    EstimateChange,
    PolicyChange,
    NewEvent,
    Review,
}

pub fn classify(
    information_existed_then: Option<bool>,
    policy_changed: bool,
    estimate_revised: bool,
) -> Kind {
    match (policy_changed, estimate_revised, information_existed_then) {
        (true, false, _) => Kind::PolicyChange,
        (false, true, Some(false)) => Kind::EstimateChange,
        (false, false, Some(true)) => Kind::Error,
        (false, false, Some(false)) => Kind::NewEvent,
        _ => Kind::Review,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unclear_cases_go_to_review() {
        assert_eq!(classify(Some(true), false, false), Kind::Error);
        assert_eq!(classify(Some(false), false, true), Kind::EstimateChange);
        assert_eq!(classify(None, false, false), Kind::Review);
        assert_eq!(classify(Some(true), true, true), Kind::Review);
    }
}
