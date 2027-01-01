//! The account a purpose was answered by on an earlier day, read from the chart as it stood then. The answer explains the past; it
//! gives no right to post to that account today.

use crate::account_resolution::request::{ChartSnapshot, ResolutionRequest};
use crate::account_resolution::resolver::resolve;
use crate::account_resolution::result::Resolution;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Historical {
    pub on: String,
    pub resolution: Resolution,
    /// Always false: a historical answer is for reading.
    pub may_post: bool,
}

pub fn as_it_stood(
    chart_then: &ChartSnapshot,
    request: &ResolutionRequest,
    day: &str,
) -> Historical {
    let asked = request.clone().on(day);
    Historical {
        on: day.to_owned(),
        resolution: resolve(chart_then, &asked),
        may_post: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_role_that_has_since_moved_is_answered_as_it_stood() {
        let then = ChartSnapshot::complete(
            3,
            vec![
                json!({"account_number": "4000", "account_type": "revenue", "role": "sales", "role_until": "2026-06-30"}),
                json!({"account_number": "4100", "account_type": "revenue", "role": "sales", "role_from": "2026-07-01"}),
            ],
        );
        let asked = ResolutionRequest::purpose("sales", "revenue");
        let march = as_it_stood(&then, &asked, "2026-03-01");
        assert_eq!(march.resolution.account(), Some("4000"));
        assert!(!march.may_post);
        assert_eq!(
            as_it_stood(&then, &asked, "2026-08-01")
                .resolution
                .account(),
            Some("4100")
        );
    }
}
