//! Policies (DISTRIBUTED-POLICIES): each place works under a pinned policy edition. Activating a policy needs the
//! authority's approval and the latest edition the node has seen; a node that has been cut off cannot quietly turn on a
//! policy that conflicts with one activated elsewhere.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyEdition {
    pub id: String,
    pub sequence: u64,
    pub approved_by_authority: bool,
}

/// Activate `proposed` on a node whose last known edition is `known`, where the authority's current is `authority`.
pub fn activate(
    proposed: &PolicyEdition,
    known: u64,
    authority: Option<u64>,
) -> Result<(), String> {
    if !proposed.approved_by_authority {
        return Err(format!("Policy {} has not been approved.", proposed.id));
    }
    if proposed.sequence <= known {
        return Err(format!(
            "Policy {} is older than the edition this node already uses.",
            proposed.id
        ));
    }
    match authority {
        None => Err(
            "The policy authority cannot be reached, so no new policy is turned on here.".into(),
        ),
        Some(current) if current != proposed.sequence => Err(format!(
            "The authority's current edition is {current}, not {}.",
            proposed.sequence
        )),
        Some(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disconnected_node_cannot_activate_a_policy() {
        let edition = PolicyEdition {
            id: "p5".into(),
            sequence: 5,
            approved_by_authority: true,
        };
        assert!(activate(&edition, 4, None).is_err());
        assert!(activate(&edition, 4, Some(6)).is_err());
        assert!(activate(&edition, 5, Some(5)).is_err());
        assert!(activate(&edition, 4, Some(5)).is_ok());
        assert!(activate(
            &PolicyEdition {
                approved_by_authority: false,
                ..edition
            },
            4,
            Some(5)
        )
        .is_err());
    }
}
