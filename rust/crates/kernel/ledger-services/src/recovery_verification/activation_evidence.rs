//! What a restore hands to the person who decides whether to switch: the report, and whether every check held.

use crate::recovery_verification::recovery_report::RecoveryReport;

pub struct Handoff<'a> {
    pub report: &'a RecoveryReport,
    pub ready: bool,
}

pub fn handoff(report: &RecoveryReport) -> Handoff<'_> {
    Handoff {
        report,
        ready: report.matches(),
    }
}
