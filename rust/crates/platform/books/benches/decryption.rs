#![forbid(unsafe_code)]
//! Opening sealed chunks through a protection provider's stand-in, for two sizes. As with sealing, this times Books'
//! wiring only and qualifies no recovery.

mod support;

use vimbai_books::container::chunking::sequence::cut;
use vimbai_books::container::encryption::chunk_decryption::open;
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
        let plain = vec![3u8; size];
        let sealed: Vec<Vec<u8>> = seal(
            &StandIn,
            &context,
            &cut("ledger", &plain, 64 * 1024).unwrap(),
        )
        .chunks
        .into_iter()
        .flatten()
        .collect();
        assert_eq!(open(&StandIn, &context, "ledger", &sealed).unwrap(), plain);
        support::time(&format!("open {size} bytes"), 50, || {
            open(&StandIn, &context, "ledger", &sealed)
        });
    }
}
