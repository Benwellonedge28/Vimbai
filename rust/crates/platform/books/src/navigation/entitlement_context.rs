//! Why an action is missing, as the person sees it: because the plan does not include it, or because their role does
//! not. The two are shown separately, so nobody is told to upgrade for something their role forbids.

use crate::capabilities::availability::Availability;

pub fn reason(answer: &Availability) -> Option<&'static str> {
    match answer {
        Availability::Available => None,
        Availability::NotEntitled(_) => Some("Your plan does not include this."),
        Availability::Unauthorized(_) => Some("Your role in this Book does not include this."),
        Availability::ServiceUnavailable(_) => {
            Some("This is not available right now. Try again later.")
        }
        Availability::Unsupported(_) => Some("This is not available for this Book."),
        Availability::Unresolved(_) => Some("This Book's type needs to be confirmed first."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_limit_and_a_role_limit_read_differently() {
        let plan = reason(&Availability::NotEntitled("x".into()));
        let role = reason(&Availability::Unauthorized("x".into()));
        assert_ne!(plan, role);
        assert_eq!(reason(&Availability::Available), None);
    }
}
