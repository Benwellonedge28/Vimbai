//! What a security check can be reported as: its grade and what it did not cover, for the exact edition checked. The report grants no
//! permission and gives away no detail of keys or decisions.

#[derive(Debug, PartialEq, Eq)]
pub struct SafeReport {
    pub grade: &'static str,
    pub edition: u32,
    pub limits: Vec<&'static str>,
}

pub fn safe_report(passed: bool, edition: u32, covered_all: bool) -> SafeReport {
    let mut limits = Vec::new();
    if !covered_all {
        limits.push("not every record was covered");
    }
    SafeReport {
        grade: if passed { "verified" } else { "not verified" },
        edition,
        limits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_names_its_limits_and_nothing_secret() {
        let report = safe_report(true, 3, false);
        assert_eq!(report.grade, "verified");
        assert_eq!(report.limits, vec!["not every record was covered"]);
        assert!(format!("{report:?}").find("key").is_none());
    }
}
