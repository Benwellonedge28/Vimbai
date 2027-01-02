//! Local diagnostics for a Book: a status per component, each with its Book, descriptor, snapshot edition, the reason
//! given and whether the report is complete. A component with no report shows as not reported, never as fine.

use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentReport {
    pub book: String,
    pub component: String,
    pub snapshot_edition: u32,
    pub reason: String,
    pub complete: bool,
}

pub fn status(expected: &[&str], reports: &[ComponentReport]) -> Vec<Value> {
    expected
        .iter()
        .map(
            |component| match reports.iter().find(|report| report.component == *component) {
                Some(report) => json!({
                    "component": component,
                    "book": report.book,
                    "snapshot_edition": report.snapshot_edition,
                    "reason": report.reason,
                    "status": if report.complete { "reported" } else { "incomplete" },
                }),
                None => json!({"component": component, "status": "not_reported"}),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_report_is_not_a_good_one() {
        let reports = [ComponentReport {
            book: "b".into(),
            component: "ledger".into(),
            snapshot_edition: 2,
            reason: "ok".into(),
            complete: true,
        }];
        let shown = status(&["ledger", "documents"], &reports);
        assert_eq!(shown[0]["status"], json!("reported"));
        assert_eq!(shown[1]["status"], json!("not_reported"));
    }
}
