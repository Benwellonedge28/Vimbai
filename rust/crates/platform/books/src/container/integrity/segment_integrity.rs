//! A segment is intact when its joined bytes hash to the segment digest in the manifest.

pub fn intact(bytes: &[u8], recorded: &str) -> bool {
    vimbai_common::hash::sha256_hex(bytes) == recorded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_segment_is_checked() {
        assert!(intact(
            b"ledger",
            &vimbai_common::hash::sha256_hex(b"ledger")
        ));
        assert!(!intact(
            b"ledger!",
            &vimbai_common::hash::sha256_hex(b"ledger")
        ));
    }
}
