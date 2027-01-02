//! A finding written for programs: a versioned record with its code, severity, grade and the coverage of the check that made it. Two
//! findings with the same code keep their own coverage.

use crate::diagnostics::severity::Finding;
use crate::foundation::contracts::Coverage;

pub const FORMAT: &str = "ledger-finding/1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineFinding {
    pub finding: Finding,
    pub coverage: Coverage,
}

impl MachineFinding {
    /// `ledger-finding/1;finding;checked;of`.
    pub fn written(&self) -> String {
        let (checked, of) = match self.coverage {
            Coverage::Complete { records } => (records, records),
            Coverage::Partial { checked, of } => (checked, of),
        };
        format!("{FORMAT};{};{checked};{of}", self.finding.written())
    }

    pub fn read(text: &str) -> Option<Self> {
        let rest = text.strip_prefix(FORMAT)?.strip_prefix(';')?;
        let mut parts = rest.rsplitn(3, ';');
        let of: u64 = parts.next()?.parse().ok()?;
        let checked: u64 = parts.next()?.parse().ok()?;
        Some(Self {
            finding: Finding::read(parts.next()?)?,
            coverage: Coverage::of(checked, of),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::severity::{EvidenceGrade, Severity};

    #[test]
    fn a_whole_and_a_partial_finding_with_one_code_keep_their_own_coverage() {
        let finding = Finding {
            code: "ledger.chain_broken".into(),
            severity: Severity::Critical,
            grade: EvidenceGrade::Observed,
        };
        let whole = MachineFinding {
            finding: finding.clone(),
            coverage: Coverage::of(10, 10),
        };
        let part = MachineFinding {
            finding,
            coverage: Coverage::of(4, 10),
        };
        assert_eq!(MachineFinding::read(&whole.written()), Some(whole.clone()));
        assert_eq!(MachineFinding::read(&part.written()), Some(part.clone()));
        assert_ne!(whole.written(), part.written());
        assert_eq!(MachineFinding::read("other/1;x"), None);
    }
}
