//! A Merkle leaf under RFC 6962: SHA-256 of the byte 0x00 followed by the leaf data, here an entry's 32-byte commitment.

use sha2::{Digest as _, Sha256};

use crate::integrity::merkle::node::LEAF_PREFIX;

pub fn leaf(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update([LEAF_PREFIX]);
    hasher.update(data);
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_leaf_matches_rfc_6962() {
        // MRK-02 of the design: the leaf hash of empty data under RFC 6962.
        assert_eq!(
            hex::encode(leaf(b"")),
            "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d"
        );
    }
}
