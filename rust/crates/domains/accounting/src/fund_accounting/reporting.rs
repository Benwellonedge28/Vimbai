//! Fund reporting: restricted and unrestricted movements and the obligations still held are reported separately, with
//! exact coverage.

use vimbai_common::Money;

pub struct FundReport {
    pub restricted: Money,
    pub unrestricted: Money,
    pub obligations: Money,
    pub coverage_complete: bool,
}

pub fn headline(report: &FundReport) -> String {
    let coverage = if report.coverage_complete {
        "complete"
    } else {
        "incomplete"
    };
    format!(
        "restricted {}, unrestricted {}, obligations {}, coverage {coverage}",
        report.restricted.to_every_place(),
        report.unrestricted.to_every_place(),
        report.obligations.to_every_place()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_is_always_stated() {
        let report = FundReport {
            restricted: Money::zero(),
            unrestricted: Money::zero(),
            obligations: Money::zero(),
            coverage_complete: false,
        };
        assert!(headline(&report).ends_with("coverage incomplete"));
    }
}
