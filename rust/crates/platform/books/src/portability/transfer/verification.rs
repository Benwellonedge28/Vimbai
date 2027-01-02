//! Verifying a transfer: the bytes that arrived are the container that was sent, by its own digest.

use crate::container::integrity::container_integrity;

pub fn arrived_whole(received: &[u8], sent_sha256: &str) -> bool {
    container_integrity::check(received).is_ok()
        && vimbai_common::hash::sha256_hex(received) == sent_sha256
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn a_damaged_arrival_fails() {
        let (_, bytes) = sample_container();
        let digest = vimbai_common::hash::sha256_hex(&bytes);
        assert!(arrived_whole(&bytes, &digest));
        assert!(!arrived_whole(&bytes[1..], &digest));
    }
}
