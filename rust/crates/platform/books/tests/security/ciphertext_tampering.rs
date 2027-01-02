//! A sealed chunk that was tampered with, or moved, does not open, and nothing of its segment is released.

use vimbai_books::container::chunking::sequence::cut;
use vimbai_books::container::encryption::chunk_decryption::open;
use vimbai_books::container::encryption::chunk_encryption::seal;
use vimbai_books::container::encryption::context::Context;
use vimbai_books::container::encryption::provider::ChunkProtector;
use vimbai_books::contracts::Outcome;

/// A stand-in provider for the test that binds each chunk to its place with a digest. It is not protection.
struct Binding;

impl ChunkProtector for Binding {
    fn seal(&self, bound: &[u8], bytes: &[u8]) -> Outcome<Vec<u8>> {
        let mut out = vimbai_common::hash::sha256_hex(&[bound, bytes].concat()).into_bytes();
        out.extend_from_slice(bytes);
        Outcome::Qualified(out)
    }
    fn open(&self, bound: &[u8], sealed: &[u8]) -> Outcome<Vec<u8>> {
        if sealed.len() < 64 {
            return Outcome::Unqualified("too short".into());
        }
        let (tag, bytes) = sealed.split_at(64);
        if vimbai_common::hash::sha256_hex(&[bound, bytes].concat()).as_bytes() == tag {
            Outcome::Qualified(bytes.to_vec())
        } else {
            Outcome::Unqualified("tampered".into())
        }
    }
    fn profile(&self) -> &str {
        "test-only"
    }
}

#[test]
fn a_tampered_chunk_releases_nothing() {
    let context = Context::new("vbook-1", 1, 1).unwrap();
    let sealed: Vec<Vec<u8>> = seal(
        &Binding,
        &context,
        &cut("ledger", b"opening balance 100.00", 8).unwrap(),
    )
    .chunks
    .into_iter()
    .flatten()
    .collect();
    assert_eq!(
        open(&Binding, &context, "ledger", &sealed).unwrap(),
        b"opening balance 100.00"
    );
    let mut tampered = sealed.clone();
    let last = tampered[1].len() - 1;
    tampered[1][last] ^= 1;
    assert!(open(&Binding, &context, "ledger", &tampered).is_err());
}
