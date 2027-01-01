//! How the old validation report is read now: its pass or fail is kept as given, its totals are shown as the old report's, and it never
//! counts as the current check's verdict.

use crate::compatibility::legacy_double_entry::LegacyReport;

#[derive(Debug, PartialEq, Eq)]
pub struct ReadLegacy {
    pub old_verdict: bool,
    pub old_totals: (String, String),
    pub current_verdict: Option<bool>,
}

pub fn read_legacy(report: &LegacyReport) -> ReadLegacy {
    ReadLegacy {
        old_verdict: report.published.valid,
        old_totals: (
            report.published.total_debits.to_fixed(6),
            report.published.total_credits.to_fixed(6),
        ),
        current_verdict: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compatibility::legacy_double_entry::legacy_report;
    use vimbai_common::Money;

    #[test]
    fn the_old_verdict_is_kept_and_no_current_verdict_comes_from_it() {
        let m = |text: &str| Money::parse(text).unwrap();
        let read = read_legacy(&legacy_report(&[(m("5"), m("0")), (m("0"), m("5"))]));
        assert!(read.old_verdict);
        assert_eq!(read.old_totals, ("5.000000".into(), "5.000000".into()));
        assert_eq!(read.current_verdict, None);
    }
}
