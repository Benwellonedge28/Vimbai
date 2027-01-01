//! The context a ledger service reads in: which Book and organisation, who is asking, at which cut, in which currency and basis,
//! under which policy, with what budget. Each part is carried as it was given and none is made up: a missing Book, caller or cut
//! is a refusal, not a default. Context is not authority: it records what the caller's own checks decided, and a service never
//! decides access from it.

pub mod book_context;
pub mod caller_context;
pub mod consistency_context;
pub mod currency_context;
pub mod evidence_context;
pub mod execution_context;
pub mod financial_context;
pub mod organisation_context;
pub mod policy_context;
pub mod request;
pub mod snapshot_context;
pub mod temporal_context;
pub mod validation;

pub use request::ServiceRequest;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::ServiceScope;

    #[test]
    fn two_contexts_with_one_title_but_other_cuts_callers_and_budgets_stay_two() {
        let scope = ServiceScope::book("tenant", "book").unwrap();
        let one = ServiceRequest::new("trial balance", scope.clone(), "caller-1", Some(7))
            .with_budget(100);
        let two = ServiceRequest::new("trial balance", scope, "caller-2", Some(8)).with_budget(200);
        assert_eq!(one.title, two.title);
        assert_ne!(one, two);
    }
}
