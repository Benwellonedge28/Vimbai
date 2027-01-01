//! The entries read are the entries expected, by id, not by count.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::completeness::of_entries;
use crate::financial_integrity::evidence::Evidence;
use crate::foundation::completeness::Completeness;

pub fn check(evidence: &Evidence) -> Status {
    let report = of_entries(&evidence.journal, evidence.expected_entries.as_deref());
    match report.completeness {
        Completeness::Complete => Status::Pass,
        Completeness::Unknown => {
            Status::Indeterminate("nothing says which entries to expect".into())
        }
        Completeness::Partial => Status::Fail(
            report
                .missing
                .iter()
                .map(|id| format!("entry {id} was expected and not read"))
                .chain(
                    report
                        .unexpected
                        .iter()
                        .map(|id| format!("entry {id} was read and not expected")),
                )
                .collect(),
        ),
    }
}
