//! Whose word a piece of distributed evidence carries: the owner's namespace and the epoch it was seen in. Evidence from two namespaces,
//! or two epochs, is never compared as though it were one authority's.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityRef {
    pub namespace: String,
    pub epoch: u64,
}

impl AuthorityRef {
    pub fn comparable(&self, other: &Self) -> bool {
        self.namespace == other.namespace && self.epoch == other.epoch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_from_another_namespace_or_epoch_is_not_compared() {
        let at = |ns: &str, epoch| AuthorityRef {
            namespace: ns.into(),
            epoch,
        };
        assert!(at("server", 3).comparable(&at("server", 3)));
        assert!(!at("server", 3).comparable(&at("server", 4)));
        assert!(!at("server", 3).comparable(&at("device", 3)));
    }
}
