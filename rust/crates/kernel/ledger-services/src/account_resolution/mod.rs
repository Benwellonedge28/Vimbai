//! Which account a posting goes to, decided once, against one pinned copy of the chart. An account named by the caller is checked
//! and used or refused; a purpose is answered by the one account carrying its role; an older Book's roleless chart is read by name
//! only through an explicit compatibility path. Ambiguous, missing, inactive and unavailable are separate answers, and none of them
//! becomes another account.

pub mod ambiguity;
pub mod batch_resolution;
pub mod candidates;
pub mod compatibility;
pub mod eligibility;
pub mod historical_resolution;
pub mod inactive_account;
pub mod lookup;
pub mod missing_account;
pub mod purpose;
pub mod purpose_reference;
pub mod request;
pub mod resolution_evidence;
pub mod resolution_policy;
pub mod resolver;
pub mod result;
pub mod role_reference;

pub use request::{ChartSnapshot, ResolutionRequest, Selector};
pub use resolver::resolve;
pub use result::Resolution;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn two_candidates_are_both_kept_as_an_ambiguity() {
        let chart = ChartSnapshot::complete(
            1,
            vec![
                json!({"account_number": "6610", "name": "Fuel and oil", "account_type": "expense"}),
                json!({"account_number": "6620", "name": "Fuel for vans", "account_type": "expense"}),
            ],
        );
        let answer = resolve(&chart, &ResolutionRequest::legacy_name("fuel", "expense"));
        match answer {
            Resolution::Ambiguous(found) => {
                let numbers: Vec<&str> = found.iter().map(|one| one.number.as_str()).collect();
                assert_eq!(numbers, vec!["6610", "6620"]);
            }
            other => panic!("{other:?}"),
        }
    }
}
