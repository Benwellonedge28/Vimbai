#![forbid(unsafe_code)]

//! How the cost grows with the digits asked for.

mod timing;

use timing::{conditions, time};
use vimbai_common::numeric::approximation::{exponential, natural_logarithm, square_root};
use vimbai_common::numeric::decimal::{
    compare_decimal, multiply_decimal, subtract_decimal, Decimal,
};
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{QuantizationPolicy, RoundingMode};

fn main() {
    conditions("answers to more and more places");
    for size in [20, 200, 2_000] {
        let nines = "9".repeat(size).parse().expect("digits");
        let nines = Decimal::from_parts(nines, Scale::WHOLE);
        // (10^n - 1)^2 is n-1 nines, an 8, n-1 zeros and a 1
        let square = format!("{}8{}1", "9".repeat(size - 1), "0".repeat(size - 1));
        let square = Decimal::from_parts(square.parse().expect("digits"), Scale::WHOLE);
        time("multiply_decimal", size, &square, |budget| {
            multiply_decimal(&nines, &nines, budget)
        });
    }
    let two = Decimal::from_integer(2);
    for places in [20_u16, 100, 400] {
        let size = usize::from(places);
        // what undoes each has to give two again
        let shown = Scale::new(i32::from(places) - 5);
        let policy = QuantizationPolicy::to_places(shown, RoundingMode::HalfEven);
        time("square_root, squared", size, &true, |budget| {
            let root = square_root(&two, places, budget)?.rounded(&policy, budget)?;
            let square = multiply_decimal(&root, &root, budget)?;
            let close = Decimal::from_parts(1.into(), Scale::new(i32::from(places) - 6));
            let gap = subtract_decimal(&square, &two, budget)?;
            let gap = if gap.sign() == Decimal::from_integer(-1).sign() {
                gap.negated()
            } else {
                gap
            };
            Ok(compare_decimal(&gap, &close, budget)?.is_lt())
        });
        time("logarithm of exponential", size, &true, |budget| {
            let grown = exponential(&two, places + 5, budget)?.rounded(&policy, budget)?;
            let back = natural_logarithm(&grown, places, budget)?;
            let nearly = QuantizationPolicy::to_places(
                Scale::new(i32::from(places) - 6),
                RoundingMode::HalfEven,
            );
            let back = back.rounded(&nearly, budget)?;
            Ok(compare_decimal(&back, &two, budget)?.is_eq())
        });
    }
}
