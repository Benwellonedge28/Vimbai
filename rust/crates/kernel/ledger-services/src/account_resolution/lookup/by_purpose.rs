//! The account a purpose maps to on a day: one, or an ambiguity when the chart gives it to more than one.

use crate::account_resolution::request::{ChartSnapshot, ResolutionRequest};
use crate::account_resolution::resolution_policy::ResolutionPolicy;
use crate::account_resolution::resolver::resolve_under;
use crate::account_resolution::result::Resolution;

pub fn by_purpose(
    chart: &ChartSnapshot,
    purpose: &str,
    kind: &str,
    day: Option<&str>,
) -> Resolution {
    let mut asked = ResolutionRequest::purpose(purpose, kind);
    asked.effective = day.map(str::to_owned);
    resolve_under(chart, &asked, &ResolutionPolicy::roles_only())
}
