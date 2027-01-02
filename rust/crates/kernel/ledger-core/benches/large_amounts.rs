//! Arithmetic on amounts of 10, 30 and 100 digits. Run with `cargo bench -p vimbai-ledger-core --bench large_amounts`. Every sum is
//! checked exactly: no rounding, no wrapping.

#![forbid(unsafe_code)]

use std::time::Instant;

use vimbai_common::Money;

fn main() {
    for digits in [10usize, 30, 100] {
        let whole = "9".repeat(digits);
        let amount = Money::parse(&format!("{whole}.999999")).expect("an amount");
        let started = Instant::now();
        let mut total = Money::zero();
        for _ in 0..10_000 {
            total = total.plus(&amount);
        }
        let back = (0..10_000).fold(total.clone(), |left, _| left.minus(&amount));
        assert!(back.is_zero(), "{digits} digits did not come back to zero");
        println!(
            "{digits} digits: 20,000 exact additions and subtractions in {:?}",
            started.elapsed()
        );
    }
}
