//! Making digests, and checking bytes against them.

mod sha256;
mod streaming;
mod verification;

pub use sha256::sha256;
pub use streaming::{digest_reader, StreamDigest};
pub use verification::verify_digest;
