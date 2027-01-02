//! Encoding a chunk with a codec.

use super::profiles::Codec;

pub fn encode(codec: Codec, bytes: &[u8]) -> Vec<u8> {
    match codec {
        Codec::Stored => bytes.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_is_the_bytes_as_they_are() {
        assert_eq!(encode(Codec::Stored, b"abc"), b"abc");
    }
}
