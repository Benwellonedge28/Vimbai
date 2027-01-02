//! The manifest is intact when its canonical bytes hash to the digest the integrity manifest records for it.

pub fn intact(manifest_bytes: &[u8], recorded: &str) -> bool {
    vimbai_common::hash::sha256_hex(manifest_bytes) == recorded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_manifest_is_caught() {
        let recorded = vimbai_common::hash::sha256_hex(b"{}");
        assert!(intact(b"{}", &recorded));
        assert!(!intact(b"{ }", &recorded));
    }
}
