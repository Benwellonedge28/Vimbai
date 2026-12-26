#![forbid(unsafe_code)]

//! Adding up many amounts, and running totals.

mod timing;

use timing::{conditions, time};
use vimbai_common::accumulation::{sum_measures, Measure};
use vimbai_common::numeric::decimal::Decimal;
use vimbai_common::numeric::precision::Scale;
use vimbai_common::primitives::values::Presence;

fn main() {
    conditions("adding up amounts of 0.001");
    for size in [1_001, 10_010, 100_100] {
        let thousandth = Measure::new(Decimal::from_parts(1.into(), Scale::new(3)), "USD");
        let expected = Measure::new(Decimal::from_parts(size.into(), Scale::new(3)), "USD");
        time("sum_measures", size, &expected, |budget| {
            let values = std::iter::repeat_n(&thousandth, size).cloned();
            sum_measures("USD", values.map(Presence::Present), budget)
        });
    }
}
