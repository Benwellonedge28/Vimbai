//! What a resolution was based on: the account and the edition of its record, the purpose, the chart edition and the reason. A chart
//! that has moved on since means the answer is checked again before it is used.

use crate::account_resolution::request::ChartSnapshot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolutionEvidence {
    pub account: String,
    pub record_edition: String,
    pub purpose: String,
    pub chart_edition: u64,
    pub reason: String,
}

impl ResolutionEvidence {
    /// Whether the chart is still the one this answer was given against, and the account record the same.
    pub fn still_holds(&self, chart: &ChartSnapshot) -> bool {
        chart.edition == self.chart_edition
            && chart.accounts.iter().any(|account| {
                account
                    .get("account_number")
                    .and_then(serde_json::Value::as_str)
                    == Some(self.account.as_str())
                    && edition_of(account) == self.record_edition
            })
    }
}

/// The edition of an account record: when it was last changed, as the store wrote it.
pub fn edition_of(account: &serde_json::Value) -> String {
    account
        .get("updated_at")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_changed_chart_or_record_needs_the_answer_checked_again() {
        let evidence = ResolutionEvidence {
            account: "4000".into(),
            record_edition: "t1".into(),
            purpose: "sales".into(),
            chart_edition: 5,
            reason: "role".into(),
        };
        let same = ChartSnapshot::complete(
            5,
            vec![json!({"account_number": "4000", "updated_at": "t1"})],
        );
        assert!(evidence.still_holds(&same));
        let renamed = ChartSnapshot::complete(
            5,
            vec![json!({"account_number": "4000", "updated_at": "t2"})],
        );
        assert!(!evidence.still_holds(&renamed));
        assert!(!evidence.still_holds(&ChartSnapshot::complete(6, same.accounts.clone())));
    }
}
