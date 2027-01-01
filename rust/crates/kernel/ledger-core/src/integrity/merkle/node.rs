//! A node of a Merkle tree under RFC 6962: SHA-256 of the byte 0x01, then the left child's digest, then the right child's. The prefix
//! means a node can never be passed off as a leaf, whose prefix is 0x00.

use sha2::{Digest as _, Sha256};

pub const NODE_PREFIX: u8 = 0x01;
pub const LEAF_PREFIX: u8 = 0x00;

pub fn node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update([NODE_PREFIX]);
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(data: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update([LEAF_PREFIX]);
        hasher.update(data);
        hasher.finalize().into()
    }

    #[test]
    fn a_node_matches_an_independent_computation_and_order_matters() {
        // worked out separately with Python's hashlib: sha256(01 || sha256(00 'a') || sha256(00 'b'))
        assert_eq!(
            hex::encode(node(&leaf(b"a"), &leaf(b"b"))),
            "b137985ff484fb600db93107c77b0365c80d78f5b429ded0fd97361d077999eb"
        );
        assert_eq!(
            hex::encode(node(&leaf(b""), &leaf(b""))),
            "fe43d66afa4a9a5c4f9c9da89f4ffb52635c8f342e7ffb731d68e36c5982072a"
        );
        assert_ne!(
            node(&leaf(b"a"), &leaf(b"b")),
            node(&leaf(b"b"), &leaf(b"a"))
        );
    }
}
