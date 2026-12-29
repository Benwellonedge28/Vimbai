//! Whether a condition is met, only on evidence.

/// Met with the evidence that shows it, not met with the evidence that shows that, or unresolved. A condition nobody has shown
/// either way is unresolved, never met.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConditionStatus {
    Met { evidence: String },
    NotMet { evidence: String },
    Unresolved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    pub description: String,
    pub status: ConditionStatus,
}

/// Every condition together: met only when each is met, not met when any is not met, and otherwise unresolved. One met and one
/// unshown is unresolved, so an obligation that waits on them is not yet owed.
pub fn all_of(conditions: &[Condition]) -> ConditionStatus {
    if let Some(failed) = conditions.iter().find_map(|one| match &one.status {
        ConditionStatus::NotMet { evidence } => Some(evidence.clone()),
        _ => None,
    }) {
        return ConditionStatus::NotMet { evidence: failed };
    }
    if conditions
        .iter()
        .any(|one| one.status == ConditionStatus::Unresolved)
    {
        return ConditionStatus::Unresolved;
    }
    ConditionStatus::Met {
        evidence: conditions
            .iter()
            .filter_map(|one| match &one.status {
                ConditionStatus::Met { evidence } => Some(evidence.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("; "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn condition(status: ConditionStatus) -> Condition {
        Condition {
            description: "a condition".to_owned(),
            status,
        }
    }

    #[test]
    fn one_condition_met_and_one_unshown_is_unresolved_never_met() {
        let met = condition(ConditionStatus::Met {
            evidence: "signed delivery note".to_owned(),
        });
        assert_eq!(
            all_of(&[met.clone(), condition(ConditionStatus::Unresolved)]),
            ConditionStatus::Unresolved
        );
        let failed = condition(ConditionStatus::NotMet {
            evidence: "inspection failed".to_owned(),
        });
        assert!(matches!(
            all_of(&[met.clone(), failed, condition(ConditionStatus::Unresolved)]),
            ConditionStatus::NotMet { .. }
        ));
        assert!(matches!(all_of(&[met]), ConditionStatus::Met { .. }));
    }
}
