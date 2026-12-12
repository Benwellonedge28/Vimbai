//! Digest the executor's exact canonical command bytes.

use vimbai_common::hash::sha256_hex;

pub(crate) fn digest(canonical_command: &[u8]) -> String {
    sha256_hex(canonical_command)
}
