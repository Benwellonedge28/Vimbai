//! Cancelling a run: outcomes already reached are kept, and the checks not reached are marked not run.

use std::collections::BTreeMap;

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::execution::plan::Plan;

pub fn cancel(plan: &Plan, reached: &BTreeMap<Check, Status>) -> BTreeMap<Check, Status> {
    plan.order
        .iter()
        .map(|check| {
            (
                *check,
                reached
                    .get(check)
                    .cloned()
                    .unwrap_or_else(|| Status::NotRun("the run was cancelled".into())),
            )
        })
        .collect()
}
