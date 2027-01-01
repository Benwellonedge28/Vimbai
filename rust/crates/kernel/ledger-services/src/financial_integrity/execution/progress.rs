//! Progress as checks finished out of checks planned. It says nothing about the grade.

use std::collections::BTreeMap;

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::execution::plan::Plan;

pub fn of(plan: &Plan, reached: &BTreeMap<Check, Status>) -> (usize, usize) {
    (
        plan.order
            .iter()
            .filter(|check| reached.contains_key(check))
            .count(),
        plan.order.len(),
    )
}
