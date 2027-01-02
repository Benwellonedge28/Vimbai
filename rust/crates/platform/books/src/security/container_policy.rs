//! The protection policy for a container's record kinds, kept with the decision reference the policy owner returned.
//! Recognising a container says nothing about whether its protection was decided.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainerPolicy {
    pub record_kind: String,
    pub decision_ref: Option<String>,
}

pub fn decided(policy: &ContainerPolicy, _recognised: bool) -> bool {
    policy.decision_ref.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognition_is_not_a_decision() {
        assert!(!decided(
            &ContainerPolicy {
                record_kind: "ledger".into(),
                decision_ref: None
            },
            true
        ));
    }
}
