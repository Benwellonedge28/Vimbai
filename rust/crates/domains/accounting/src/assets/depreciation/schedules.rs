//! Depreciation schedules: each component and period has its charge and its posting tracked apart, so a run stopped part
//! way through resumes only the rows still unresolved.

pub struct Row {
    pub component: String,
    pub period: String,
    pub posted: bool,
}

pub fn to_resume(rows: &[Row]) -> Vec<(&str, &str)> {
    rows.iter()
        .filter(|row| !row.posted)
        .map(|row| (row.component.as_str(), row.period.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_run_resumes_only_unposted_rows() {
        let rows = vec![
            Row {
                component: "van".into(),
                period: "2027-01".into(),
                posted: true,
            },
            Row {
                component: "roof".into(),
                period: "2027-01".into(),
                posted: false,
            },
        ];
        assert_eq!(to_resume(&rows), vec![("roof", "2027-01")]);
    }
}
