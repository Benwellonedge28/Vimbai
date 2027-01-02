//! Publishing a container. It counts as published only when the store's receipt names the same container id and
//! digest as the bytes written; an interrupted or mismatched write stays unpublished.

use crate::container::Status;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub container_id: String,
    pub sha256: String,
    pub durable: bool,
}

pub fn publication(
    written_id: &str,
    written: &[u8],
    receipt: Option<&Receipt>,
    structurally_complete: bool,
) -> Status {
    let published = matches!(
        receipt,
        Some(receipt) if receipt.durable && receipt.container_id == written_id && receipt.sha256 == vimbai_common::hash::sha256_hex(written)
    );
    Status {
        structurally_complete,
        protected: false,
        published: published && structurally_complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_durable_receipt_publishes() {
        let bytes = b"container";
        let good = Receipt {
            container_id: "vbook-1".into(),
            sha256: vimbai_common::hash::sha256_hex(bytes),
            durable: true,
        };
        assert!(publication("vbook-1", bytes, Some(&good), true).published);
        assert!(!publication("vbook-1", bytes, None, true).published);
        assert!(
            !publication(
                "vbook-1",
                bytes,
                Some(&Receipt {
                    durable: false,
                    ..good.clone()
                }),
                true
            )
            .published
        );
        assert!(!publication("vbook-2", bytes, Some(&good), true).published);
        assert!(!publication("vbook-1", bytes, Some(&good), false).published);
    }
}
