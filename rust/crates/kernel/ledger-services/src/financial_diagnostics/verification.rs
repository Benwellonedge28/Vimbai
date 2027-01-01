//! A finding checked again from the same evidence: seen again, or not.

use crate::financial_diagnostics::detection::diagnose;
use crate::financial_diagnostics::diagnostic_request::DiagnosticRequest;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::evidence::Evidence;

pub fn seen_again(finding: &Finding, evidence: &Evidence) -> bool {
    let request = DiagnosticRequest {
        families: vec![finding.family],
        cut: evidence.cut,
    };
    diagnose(&request, evidence)
        .findings()
        .iter()
        .any(|again| again.records == finding.records)
}
