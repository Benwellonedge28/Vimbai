//! The depreciation schedule: each component's eligibility is checked using its ready-for-use date and the fixed asset
//! register revision.

pub struct Component {
    pub id: String,
    pub ready_on: Option<String>,
    pub register_revision: u64,
}

pub fn eligible<'a>(
    components: &'a [Component],
    period_end: &str,
    register_revision: u64,
) -> Vec<&'a str> {
    components
        .iter()
        .filter(|component| {
            component.register_revision == register_revision
                && component
                    .ready_on
                    .as_deref()
                    .is_some_and(|ready| ready <= period_end)
        })
        .map(|component| component.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_component_not_ready_is_not_depreciated() {
        let components = vec![
            Component {
                id: "roof".into(),
                ready_on: Some("2026-10-01".into()),
                register_revision: 4,
            },
            Component {
                id: "lift".into(),
                ready_on: None,
                register_revision: 4,
            },
        ];
        assert_eq!(eligible(&components, "2027-01-31", 4), vec!["roof"]);
        assert!(eligible(&components, "2027-01-31", 5).is_empty());
    }
}
