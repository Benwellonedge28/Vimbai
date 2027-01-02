//! A collection's key envelopes: each names the protection provider, the collection and its edition. Having an envelope
//! shows neither that it can be read nor that anyone may.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionEnvelope {
    pub provider_ref: String,
    pub collection: String,
    pub edition: u32,
}

pub fn for_collection(envelope: &CollectionEnvelope, collection: &str, edition: u32) -> bool {
    envelope.collection == collection && envelope.edition == edition
}

pub fn grants_access(_envelope: &CollectionEnvelope) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_envelope_is_matched_but_grants_nothing() {
        let envelope = CollectionEnvelope {
            provider_ref: "security".into(),
            collection: "receipts".into(),
            edition: 2,
        };
        assert!(for_collection(&envelope, "receipts", 2));
        assert!(!for_collection(&envelope, "receipts", 3));
        assert!(!grants_access(&envelope));
    }
}
