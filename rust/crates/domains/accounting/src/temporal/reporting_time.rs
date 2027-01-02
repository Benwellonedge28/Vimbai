//! Reporting time: a report version is bound to its exact comparative period and the chart, policy and recorded cut it used.

#[derive(Debug, PartialEq, Eq)]
pub struct ReportVersion {
    pub period: String,
    pub comparative: String,
    pub chart_revision: u32,
    pub policy_edition: u32,
    pub cut: u64,
}

pub fn same_basis(first: &ReportVersion, second: &ReportVersion) -> bool {
    first.chart_revision == second.chart_revision && first.policy_edition == second.policy_edition
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_chart_revision_is_a_different_basis() {
        let first = ReportVersion {
            period: "2027-01".into(),
            comparative: "2026-01".into(),
            chart_revision: 3,
            policy_edition: 2,
            cut: 88,
        };
        let second = ReportVersion {
            chart_revision: 4,
            ..ReportVersion {
                period: "2027-01".into(),
                comparative: "2026-01".into(),
                chart_revision: 3,
                policy_edition: 2,
                cut: 90,
            }
        };
        assert!(!same_basis(&first, &second));
    }
}
