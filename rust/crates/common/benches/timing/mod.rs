//! Timing work whose answer is checked first. It reports and judges nothing: how fast is fast enough has not been decided.

use std::hint::black_box;
use std::time::{Duration, Instant};

use vimbai_common::errors::CommonError;
use vimbai_common::validation::{WorkBudget, WorkCost};

/// Long enough that reading the clock does not count.
const AT_LEAST: Duration = Duration::from_millis(200);

pub fn conditions(about: &str) {
    let built = if cfg!(debug_assertions) {
        "unoptimised"
    } else {
        "optimised"
    };
    println!(
        "{about}; {} {}, {built}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
}

/// Do the work once, check it, then repeat it and print the time for one. The memory is what the budget counted, not what the
/// computer used.
pub fn time<T: PartialEq + std::fmt::Debug>(
    name: &str,
    size: usize,
    expected: &T,
    work: impl Fn(&mut WorkBudget) -> Result<T, CommonError>,
) {
    let limit = u64::MAX / 4;
    let budget = || {
        WorkBudget::new(WorkCost {
            work: limit,
            bytes: limit,
        })
    };
    let mut first = budget();
    assert_eq!(work(&mut first).as_ref(), Ok(expected), "{name}");

    let started = Instant::now();
    let mut times = 0_u32;
    while started.elapsed() < AT_LEAST {
        black_box(work(&mut budget())).expect("it worked the first time");
        times += 1;
    }
    let each = started.elapsed() / times;
    println!(
        "{name:<28} size {size:>8}  {each:>12.2?}  {:>12} bytes counted",
        first.bytes_peak()
    );
}
