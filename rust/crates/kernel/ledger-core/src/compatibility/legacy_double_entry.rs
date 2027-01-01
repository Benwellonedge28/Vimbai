//! The old double-entry report, kept as it was published. Its totals are shown but never taken as the ledger's qualified answer; only
//! the current checks give that.

use crate::double_entry::{validate_money_lines, ValidationReport};
use vimbai_common::Money;

#[derive(Debug, PartialEq)]
pub struct LegacyReport {
    pub published: ValidationReport,
    pub authoritative: bool,
}

pub fn legacy_report(lines: &[(Money, Money)]) -> LegacyReport {
    LegacyReport {
        published: validate_money_lines(lines),
        authoritative: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_report_is_kept_and_never_authoritative() {
        let m = |text: &str| Money::parse(text).unwrap();
        let report = legacy_report(&[(m("5"), m("0")), (m("0"), m("5"))]);
        assert!(report.published.valid);
        assert!(!report.authoritative);
    }
}
