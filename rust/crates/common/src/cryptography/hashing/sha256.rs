//! SHA-256. The arithmetic is the `sha2` library's, which Ledger Core and sign-in use as well.

use sha2::Digest as _;

use crate::cryptography::digest::Digest;

pub fn sha256(bytes: &[u8]) -> Digest {
    Digest::of_sha256(sha2::Sha256::digest(bytes).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_answers_hold() {
        for (message, digits) in [
            (
                &b""[..],
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                b"abc",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(sha256(message).hex(), digits);
        }
    }
}
