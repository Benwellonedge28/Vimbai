#![forbid(unsafe_code)]
//! Sealing chunks through a protection provider. Books has no cipher of its own, so this times the wiring around the
//! provider with a stand-in; it says nothing about the provider's own speed or protection.

mod support;

use vimbai_books::container::chunking::sequence::cut;
use vimbai_books::container::encryption::chunk_encryption::seal;
use vimbai_books::container::encryption::context::Context;
use vimbai_books::container::encryption::provider::ChunkProtector;
use vimbai_books::contracts::Outcome;

struct StandIn;

impl ChunkProtector for StandIn {
    fn seal(&self, _: &[u8], bytes: &[u8]) -> Outcome<Vec<u8>> {
        Outcome::Qualified(bytes.to_vec())
    }
    fn open(&self, _: &[u8], sealed: &[u8]) -> Outcome<Vec<u8>> {
        Outcome::Qualified(sealed.to_vec())
    }
    fn profile(&self) -> &str {
        "bench-stand-in"
    }
}

fn main() {
    let context = Context::new("vbook-bench", 1, 1).unwrap();
    for size in [8 * 1024, 1024 * 1024] {
        let chunks = cut("ledger", &vec![7u8; size], 64 * 1024).unwrap();
        assert!(seal(&StandIn, &context, &chunks).complete());
        support::time(&format!("seal {size} bytes"), 50, || {
            seal(&StandIn, &context, &chunks)
        });
    }
}
