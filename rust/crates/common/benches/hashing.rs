#![forbid(unsafe_code)]

//! SHA-256, held at once and read in pieces.

mod timing;

use timing::{conditions, time};
use vimbai_common::cryptography::hashing::{digest_reader, sha256};

/// The digest of a million times the letter a, published in FIPS 180.
const PUBLISHED: &str = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";

fn main() {
    conditions("SHA-256");
    assert_eq!(sha256(&vec![b'a'; 1_000_000]).hex(), PUBLISHED);
    for size in [100, 10_000, 1_000_000] {
        let bytes = vec![b'a'; size];
        let expected = sha256(&bytes);
        time("sha256", size, &expected, |_| Ok(sha256(&bytes)));
        time("digest_reader", size, &expected, |budget| {
            digest_reader(&bytes[..], size as u64, budget)
        });
    }
}
