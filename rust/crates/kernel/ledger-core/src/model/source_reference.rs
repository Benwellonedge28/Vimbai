//! Where an entry's figures came from: the outside record's namespace, its reference and the version of it used. Taking a record in does
//! not post it.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceRef {
    pub namespace: String,
    pub reference: String,
    pub version: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_reference_from_two_sources_or_two_versions_is_not_the_same_source() {
        let bank = SourceRef {
            namespace: "bank-feed".into(),
            reference: "123".into(),
            version: 1,
        };
        let shop = SourceRef {
            namespace: "shop".into(),
            ..bank.clone()
        };
        let later = SourceRef {
            version: 2,
            ..bank.clone()
        };
        assert_ne!(bank, shop);
        assert_ne!(bank, later);
    }
}
