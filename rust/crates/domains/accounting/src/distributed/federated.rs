//! Federated accounting (FEDERATED-ACCOUNTING): independent entities exchange only the accounting facts and aggregate
//! evidence each has permitted. Detail another entity has not released never reaches a consolidation.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shared {
    Aggregate {
        entity: String,
        amount: Money,
        evidence: String,
    },
    Detail {
        entity: String,
        line: String,
        amount: Money,
    },
}

/// Keep what may enter: every aggregate with evidence, and detail only from entities that released it.
pub fn admit(shared: Vec<Shared>, detail_released_by: &[&str]) -> Result<Vec<Shared>, String> {
    let mut admitted = Vec::new();
    for item in shared {
        match &item {
            Shared::Aggregate {
                evidence, entity, ..
            } if evidence.is_empty() => {
                return Err(format!("{entity}'s aggregate has no evidence."))
            }
            Shared::Detail { entity, .. } if !detail_released_by.contains(&entity.as_str()) => {
                continue
            }
            _ => admitted.push(item),
        }
    }
    Ok(admitted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreleased_detail_never_enters() {
        let shared = vec![
            Shared::Aggregate {
                entity: "a".into(),
                amount: Money::parse("100").unwrap(),
                evidence: "audit-1".into(),
            },
            Shared::Detail {
                entity: "a".into(),
                line: "salaries".into(),
                amount: Money::parse("40").unwrap(),
            },
            Shared::Detail {
                entity: "b".into(),
                line: "rent".into(),
                amount: Money::parse("10").unwrap(),
            },
        ];
        let admitted = admit(shared, &["b"]).unwrap();
        assert_eq!(admitted.len(), 2);
        assert!(!admitted
            .iter()
            .any(|item| matches!(item, Shared::Detail { entity, .. } if entity == "a")));
        assert!(admit(
            vec![Shared::Aggregate {
                entity: "c".into(),
                amount: Money::zero(),
                evidence: "".into()
            }],
            &[]
        )
        .is_err());
    }
}
