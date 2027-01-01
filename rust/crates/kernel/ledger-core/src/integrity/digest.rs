//! A SHA-256 digest of canonical bytes, with the purpose they were made for. Digests of different purposes never compare equal.

use vimbai_common::hash::sha256_hex;

use crate::canonicalisation::{CanonicalBytes, Purpose};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digest {
    pub purpose_code: u8,
    pub bytes: [u8; 32],
}

impl Digest {
    /// The only way bytes become a commitment: Common's SHA-256 over the canonical bytes.
    pub fn of(canonical: &CanonicalBytes) -> Self {
        Self {
            purpose_code: canonical.purpose().code(),
            bytes: raw(canonical.bytes()),
        }
    }

    pub(crate) fn of_bytes(purpose: Purpose, bytes: &[u8]) -> Self {
        Self {
            purpose_code: purpose.code(),
            bytes: raw(bytes),
        }
    }

    pub fn hex(&self) -> String {
        hex::encode(self.bytes)
    }
}

fn raw(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    // sha256_hex always writes 64 hexadecimal characters
    if let Ok(decoded) = hex::decode(sha256_hex(data)) {
        out.copy_from_slice(&decoded);
    }
    out
}
