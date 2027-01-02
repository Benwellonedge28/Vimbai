//! Accounting queries: qualified views of Accounting. Reading never has a side effect. When a request asked for one cut and
//! a different one was observed, the answer says so instead of presenting a complete current view.

pub mod account_search;
pub mod accounting_aggregates;
pub mod accounting_completion;
pub mod accounting_filters;
pub mod carrying_amounts;
pub mod compliance_status;
pub mod drill_down;
pub mod gross_profit;
pub mod historical_activity;
pub mod net_profit;
pub mod pagination;
pub mod pending_items;
pub mod recognised_amounts;
pub mod reconciliation_status;
pub mod reporting_readiness;
pub mod transaction_search;
pub mod working_capital_components;

/// What a query answered with, against what it asked for.
#[derive(Debug, PartialEq, Eq)]
pub enum Answered {
    AsAsked(String),
    Mismatch { asked: String, observed: String },
}

pub fn answered(asked: &str, observed: &str) -> Answered {
    if asked == observed {
        Answered::AsAsked(observed.into())
    } else {
        Answered::Mismatch {
            asked: asked.into(),
            observed: observed.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_different_cut_is_reported_as_a_mismatch() {
        assert_eq!(
            answered("C2", "C1"),
            Answered::Mismatch {
                asked: "C2".into(),
                observed: "C1".into()
            }
        );
    }
}
