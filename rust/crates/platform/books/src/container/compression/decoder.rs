//! Decoding a chunk, inside the resource limits.

use super::profiles::Codec;
use super::resource_guards;
use crate::errors::BookError;

pub fn decode(codec: Codec, bytes: &[u8]) -> Result<Vec<u8>, BookError> {
    resource_guards::within(bytes.len())?;
    match codec {
        Codec::Stored => Ok(bytes.to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::compression::encoder::encode;

    #[test]
    fn encode_and_decode_round_trip() {
        assert_eq!(
            decode(Codec::Stored, &encode(Codec::Stored, b"abc")).unwrap(),
            b"abc"
        );
    }
}
