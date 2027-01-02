//! The accounts carrying a role on a day in one chart edition. A role word is never matched against what an account is called.

use serde_json::Value;

use crate::account_resolution::request::ChartSnapshot;
use crate::account_resolution::role_reference::RoleAssignment;

pub fn carrying<'a>(chart: &'a ChartSnapshot, role: &str, day: Option<&str>) -> Vec<&'a Value> {
    chart
        .accounts
        .iter()
        .filter(|account| {
            RoleAssignment::of(account, chart.edition)
                .is_some_and(|held| held.role == role && held.holds_on(day))
        })
        .collect()
}
