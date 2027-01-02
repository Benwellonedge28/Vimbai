//! One chunk: its segment, its number in that segment, its bytes and their digest.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub segment: String,
    pub index: u32,
    pub bytes: Vec<u8>,
    pub sha256: String,
}

impl Chunk {
    pub fn new(segment: &str, index: u32, bytes: Vec<u8>) -> Self {
        let sha256 = vimbai_common::hash::sha256_hex(&bytes);
        Chunk {
            segment: segment.to_owned(),
            index,
            bytes,
            sha256,
        }
    }

    /// Whether the bytes still match the digest they were written with.
    pub fn intact(&self) -> bool {
        vimbai_common::hash::sha256_hex(&self.bytes) == self.sha256
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_byte_is_caught() {
        let mut chunk = Chunk::new("ledger", 0, b"abc".to_vec());
        assert!(chunk.intact());
        chunk.bytes[0] = b'x';
        assert!(!chunk.intact());
    }
}
