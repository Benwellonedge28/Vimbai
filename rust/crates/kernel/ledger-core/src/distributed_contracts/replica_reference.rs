//! A copy of a ledger, with how far it has caught up. A copy behind the authority answers for the point it has reached, not for now.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicaRef {
    pub replica: String,
    pub caught_up_to: u64,
}

impl ReplicaRef {
    pub fn answers_for(&self, position: u64) -> bool {
        position <= self.caught_up_to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_answers_only_up_to_where_it_has_caught_up() {
        let copy = ReplicaRef {
            replica: "phone".into(),
            caught_up_to: 40,
        };
        assert!(copy.answers_for(40));
        assert!(!copy.answers_for(41));
    }
}
