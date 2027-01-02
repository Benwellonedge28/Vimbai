#![forbid(unsafe_code)]
//! Importing two pages that share record 17: the accepted records are the distinct ids, counted once, before timing.

mod support;

use std::collections::BTreeSet;

use vimbai_books::concurrency::idempotency::Seen;

fn main() {
    let first: Vec<String> = (1..=17).map(|n| format!("r{n}")).collect();
    let second: Vec<String> = (17..=30).map(|n| format!("r{n}")).collect();
    let import = || {
        let mut seen = Seen::default();
        first
            .iter()
            .chain(&second)
            .filter(|id| seen.first_time("book-b", id))
            .cloned()
            .collect::<BTreeSet<String>>()
    };
    assert_eq!(import().len(), 30);
    support::time("import two overlapping pages", 5_000, import);
}
