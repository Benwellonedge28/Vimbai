//! Flipping, cutting and inserting bytes anywhere in a container: the reader refuses each changed container with a
//! typed error and never panics.

use vimbai_books::container::reader::{extraction, opening};

use crate::support::*;
use crate::Lcg;

#[test]
fn every_mutation_is_refused_without_a_panic() {
    let (_, bytes) = container(
        "b",
        legacy("business"),
        &[("ledger", journal("b", "u", 8))],
        8,
    );
    let mut rng = Lcg(7);
    for round in 0..500 {
        let mut mutated = bytes.clone();
        match round % 3 {
            0 => {
                let at = rng.below(mutated.len());
                mutated[at] ^= 1 << rng.below(8);
            }
            1 => mutated.truncate(rng.below(mutated.len())),
            _ => {
                let at = rng.below(mutated.len());
                mutated.insert(at, u8::try_from(rng.below(256)).unwrap());
            }
        }
        let read =
            opening::open(&mutated).and_then(|opened| extraction::extract(&opened).map(|_| ()));
        assert!(read.is_err(), "round {round} was accepted");
    }
}
