//! Governance approval requirements: the independent approvals needed and the exact edition they affect. A policy decision
//! is not the same as a durable effect.

pub fn satisfied(required: usize, approvals: &[(&str, u32)], edition: u32) -> bool {
    let mut approvers: Vec<&str> = approvals
        .iter()
        .filter(|(_, approved_edition)| *approved_edition == edition)
        .map(|(who, _)| *who)
        .collect();
    approvers.sort_unstable();
    approvers.dedup();
    approvers.len() >= required
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_approvals_from_one_person_are_one() {
        assert!(!satisfied(2, &[("u-2", 4), ("u-2", 4)], 4));
        assert!(satisfied(2, &[("u-2", 4), ("u-3", 4)], 4));
        assert!(!satisfied(2, &[("u-2", 4), ("u-3", 3)], 4));
    }
}
