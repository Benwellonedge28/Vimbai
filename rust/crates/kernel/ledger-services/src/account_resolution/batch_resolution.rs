//! Every line of one posting resolved against one chart, with a reason for each line. One line that cannot be resolved makes the
//! whole batch not ready, because half a posting is not a posting.

use crate::account_resolution::request::{ChartSnapshot, ResolutionRequest};
use crate::account_resolution::resolver::resolve;
use crate::account_resolution::result::Resolution;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub lines: Vec<Resolution>,
    pub ready: bool,
}

pub fn resolve_all(chart: &ChartSnapshot, requests: &[ResolutionRequest]) -> Batch {
    let lines: Vec<Resolution> = requests
        .iter()
        .map(|request| resolve(chart, request))
        .collect();
    let ready = lines.iter().all(|line| line.account().is_some());
    Batch { lines, ready }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn one_line_that_fails_makes_the_batch_not_ready_and_says_which() {
        let chart = ChartSnapshot::complete(
            1,
            vec![json!({"account_number": "1000", "account_type": "asset", "role": "bank"})],
        );
        let batch = resolve_all(
            &chart,
            &[
                ResolutionRequest::purpose("bank", "asset"),
                ResolutionRequest::purpose("sales", "revenue"),
            ],
        );
        assert!(!batch.ready);
        assert_eq!(batch.lines[0].account(), Some("1000"));
        assert!(matches!(batch.lines[1], Resolution::Missing(_)));
    }
}
