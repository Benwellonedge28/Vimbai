//! The detectors, each a read of the evidence. A detector without the evidence it needs says so instead of finding nothing.

pub mod balance_discrepancies;
pub mod correction_anomalies;
pub mod duplicate_movements;
pub mod incomplete_history;
pub mod missing_references;
pub mod orphaned_records;
pub mod sequence_anomalies;
pub mod stale_projections;

use crate::financial_diagnostics::diagnostic_request::DiagnosticRequest;
use crate::financial_diagnostics::diagnostic_result::{DiagnosticResult, FamilyOutcome};
use crate::financial_integrity::evidence::Evidence;

pub fn diagnose(request: &DiagnosticRequest, evidence: &Evidence) -> DiagnosticResult {
    let mut result = DiagnosticResult::default();
    for family in &request.families {
        let outcome = match *family {
            "balance_discrepancies" => balance_discrepancies::detect(evidence),
            "correction_anomalies" => correction_anomalies::detect(evidence),
            "duplicate_movements" => duplicate_movements::detect(evidence),
            "incomplete_history" => incomplete_history::detect(evidence),
            "missing_references" => missing_references::detect(evidence),
            "orphaned_records" => orphaned_records::detect(evidence),
            "sequence_anomalies" => sequence_anomalies::detect(evidence),
            "stale_projections" => stale_projections::detect(evidence),
            other => FamilyOutcome::Unavailable(format!("there is no {other} detector")),
        };
        result.families.insert(family, outcome);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::financial_diagnostics::classification::FAMILIES;
    use crate::foundation::ServiceScope;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn an_unbalanced_entry_and_a_repeated_movement_are_found_and_missing_evidence_is_said() {
        let rows = [
            json!({"id": "e1", "status": "posted", "transaction_id": "t1", "lines": [{"account_number": "1000", "debit": "5", "credit": "0"}, {"account_number": "4000", "debit": "0", "credit": "4"}]}),
            json!({"id": "e2", "status": "posted", "transaction_id": "t1", "lines": [{"account_number": "1000", "debit": "5", "credit": "0"}, {"account_number": "4000", "debit": "0", "credit": "5"}]}),
        ];
        let evidence = Evidence::of_journal(
            ServiceScope::book("u", "b").unwrap(),
            1,
            from_rows("b", &rows).unwrap(),
            ["1000".to_owned(), "4000".to_owned()].into_iter().collect(),
        );
        let result = diagnose(
            &DiagnosticRequest {
                families: FAMILIES.to_vec(),
                cut: 1,
            },
            &evidence,
        );
        let families: Vec<&str> = result
            .findings()
            .iter()
            .map(|finding| finding.family)
            .collect();
        assert!(families.contains(&"balance_discrepancies"));
        assert!(families.contains(&"duplicate_movements"));
        assert!(matches!(
            result.families["stale_projections"],
            FamilyOutcome::Unavailable(_)
        ));
    }
}
