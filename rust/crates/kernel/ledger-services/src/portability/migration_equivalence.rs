//! A migrated Book matches its source over the declared scope, apart from changes made on purpose and listed.

use crate::recovery_verification::recovery_report::RecoveryReport;

pub fn equivalent(report: &RecoveryReport, deliberate: &[String]) -> bool {
    report
        .missing
        .iter()
        .chain(report.differing.iter())
        .all(|id| deliberate.contains(id))
        && report.extra.iter().all(|id| deliberate.contains(id))
        && report.duplicated.is_empty()
}
