//! A sequence number means something only with its namespace, partition and epoch. Two fours from different namespaces are not equal.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundSequence {
    pub namespace: String,
    pub partition: String,
    pub epoch: u32,
    pub sequence: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_four_in_two_namespaces_is_two_places() {
        let at = |namespace: &str| BoundSequence {
            namespace: namespace.into(),
            partition: "p".into(),
            epoch: 1,
            sequence: 4,
        };
        assert_ne!(at("N1"), at("N2"));
        assert_eq!(at("N1"), at("N1"));
    }
}
