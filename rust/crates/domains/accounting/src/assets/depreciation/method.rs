//! The depreciation method: one method in force per component and policy period. A changed estimate is a new revision
//! for the future, never a rewrite.

pub struct MethodRevision {
    pub component: String,
    pub method: String,
    pub from_period: String,
}

pub fn method_for<'a>(
    revisions: &'a [MethodRevision],
    component: &str,
    period: &str,
) -> Result<&'a str, String> {
    let applicable: Vec<&MethodRevision> = revisions
        .iter()
        .filter(|revision| {
            revision.component == component && revision.from_period.as_str() <= period
        })
        .collect();
    applicable
        .iter()
        .max_by(|a, b| a.from_period.cmp(&b.from_period))
        .map(|revision| revision.method.as_str())
        .ok_or_else(|| format!("{component} has no method for {period}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_applies_from_its_period_on() {
        let revisions = vec![
            MethodRevision {
                component: "van".into(),
                method: "straight_line".into(),
                from_period: "2026-01".into(),
            },
            MethodRevision {
                component: "van".into(),
                method: "reducing_balance".into(),
                from_period: "2027-01".into(),
            },
        ];
        assert_eq!(
            method_for(&revisions, "van", "2026-12").unwrap(),
            "straight_line"
        );
        assert_eq!(
            method_for(&revisions, "van", "2027-02").unwrap(),
            "reducing_balance"
        );
    }
}
