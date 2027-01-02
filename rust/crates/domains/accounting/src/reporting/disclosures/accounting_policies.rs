//! Accounting policies: the policy revisions in force for the report's cut, and the reason for any change, shown beside
//! that cut.

pub struct PolicyRevision {
    pub policy: String,
    pub revision: u32,
    pub from: String,
    pub change_reason: Option<String>,
}

pub fn for_cut<'a>(revisions: &'a [PolicyRevision], cutoff: &str) -> Vec<&'a PolicyRevision> {
    let mut latest: Vec<&PolicyRevision> = Vec::new();
    for revision in revisions
        .iter()
        .filter(|revision| revision.from.as_str() <= cutoff)
    {
        match latest
            .iter_mut()
            .find(|held| held.policy == revision.policy)
        {
            Some(held) if held.revision < revision.revision => *held = revision,
            Some(_) => {}
            None => latest.push(revision),
        }
    }
    latest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_revision_in_force_at_the_cut_is_shown() {
        let revisions = vec![
            PolicyRevision {
                policy: "inventory".into(),
                revision: 1,
                from: "2025-01-01".into(),
                change_reason: None,
            },
            PolicyRevision {
                policy: "inventory".into(),
                revision: 2,
                from: "2027-01-01".into(),
                change_reason: Some("moved to average cost".into()),
            },
            PolicyRevision {
                policy: "inventory".into(),
                revision: 3,
                from: "2028-01-01".into(),
                change_reason: None,
            },
        ];
        let shown = for_cut(&revisions, "2027-01-31");
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].revision, 2);
        assert!(shown[0].change_reason.is_some());
    }
}
