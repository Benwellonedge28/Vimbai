//! A small timing harness for the Books benchmarks. Each benchmark checks its answer is right before it times anything,
//! because a fast wrong answer is not a result; timings are printed and never used to pass or fail correctness.
#![allow(dead_code)]

use std::time::{Duration, Instant};

/// Run `work` `rounds` times and print the median time per round.
pub fn time<T>(name: &str, rounds: usize, mut work: impl FnMut() -> T) {
    let mut samples: Vec<Duration> = (0..rounds.max(1))
        .map(|_| {
            let started = Instant::now();
            std::hint::black_box(work());
            started.elapsed()
        })
        .collect();
    samples.sort();
    println!(
        "{name}: median {:?} over {} rounds",
        samples[samples.len() / 2],
        samples.len()
    );
}

#[path = "../../tests/support/mod.rs"]
pub mod fixtures;
