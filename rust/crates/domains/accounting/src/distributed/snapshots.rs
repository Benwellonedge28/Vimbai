//! Snapshots (DISTRIBUTED-SNAPSHOTS): a reading pins its reporting cutoff, knowledge time, policy edition and ledger
//! read version. Readings from incompatible snapshots are refused, or combined only with the difference stated.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub scope: String,
    pub cutoff: String,
    pub knowledge_time: String,
    pub policy_edition: String,
    pub ledger_version: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Combined {
    Compatible,
    Qualified(Vec<String>),
}

/// Whether two snapshots can be read together. A different cutoff or policy refuses; a different knowledge time is
/// allowed only when the caller accepts it, and is then stated.
pub fn combine(
    a: &Snapshot,
    b: &Snapshot,
    accept_knowledge_difference: bool,
) -> Result<Combined, String> {
    if a.cutoff != b.cutoff {
        return Err(format!(
            "One reading is to {} and the other to {}.",
            a.cutoff, b.cutoff
        ));
    }
    if a.policy_edition != b.policy_edition {
        return Err(format!(
            "One reading uses policy {} and the other {}.",
            a.policy_edition, b.policy_edition
        ));
    }
    if a.knowledge_time != b.knowledge_time {
        if !accept_knowledge_difference {
            return Err("The readings were taken knowing different things.".into());
        }
        return Ok(Combined::Qualified(vec![format!(
            "{} is known to {} and {} to {}",
            a.scope, a.knowledge_time, b.scope, b.knowledge_time
        )]));
    }
    Ok(Combined::Compatible)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(scope: &str, knowledge: &str) -> Snapshot {
        Snapshot {
            scope: scope.into(),
            cutoff: "2027-01-31".into(),
            knowledge_time: knowledge.into(),
            policy_edition: "p1".into(),
            ledger_version: 9,
        }
    }

    #[test]
    fn mixed_snapshots_are_refused_or_qualified() {
        assert_eq!(
            combine(&snapshot("a", "t1"), &snapshot("b", "t1"), false).unwrap(),
            Combined::Compatible
        );
        assert!(combine(&snapshot("a", "t1"), &snapshot("b", "t2"), false).is_err());
        assert!(matches!(
            combine(&snapshot("a", "t1"), &snapshot("b", "t2"), true).unwrap(),
            Combined::Qualified(_)
        ));
        let other_policy = Snapshot {
            policy_edition: "p2".into(),
            ..snapshot("b", "t1")
        };
        assert!(combine(&snapshot("a", "t1"), &other_policy, true).is_err());
    }
}
