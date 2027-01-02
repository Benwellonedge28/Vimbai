//! A plan's commercial state. Paying for a feature is not permission to use it in a Book; that is still the access
//! owner's answer.

use crate::contracts::Outcome;

/// Whether a person may use a paid feature: the plan includes it and their role is granted it. Neither alone does.
pub fn may_use(entitled: &Outcome<bool>, role_granted: &Outcome<bool>) -> bool {
    entitled.qualified() == Some(&true) && role_granted.qualified() == Some(&true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paid_plan_is_not_an_access_grant() {
        assert!(!may_use(
            &Outcome::Qualified(true),
            &Outcome::Qualified(false)
        ));
        assert!(may_use(
            &Outcome::Qualified(true),
            &Outcome::Qualified(true)
        ));
    }
}
