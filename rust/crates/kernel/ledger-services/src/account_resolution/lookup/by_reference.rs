//! An account by a reference that names the chart edition it was taken from. A reference to another edition is answered from that
//! edition's chart, never from today's.

use serde_json::Value;

use crate::account_resolution::lookup::by_identifier::by_number;
use crate::account_resolution::request::ChartSnapshot;
use crate::foundation::ServiceError;

pub fn by_reference<'a>(
    charts: &'a [ChartSnapshot],
    edition: u64,
    number: &str,
) -> Result<Option<&'a Value>, ServiceError> {
    let chart = charts
        .iter()
        .find(|chart| chart.edition == edition)
        .ok_or_else(|| ServiceError::UnknownVersion(format!("chart edition {edition}")))?;
    by_number(chart, number)
}
