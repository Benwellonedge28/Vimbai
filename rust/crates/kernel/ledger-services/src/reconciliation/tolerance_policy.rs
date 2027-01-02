//! How far apart two amounts may be and still match, set per currency. A currency with no tolerance set matches only exactly; there
//! is no cent rule for every currency.

use std::collections::BTreeMap;

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct TolerancePolicy {
    pub edition: u64,
    pub by_currency: BTreeMap<String, Money>,
}

impl TolerancePolicy {
    pub fn close_enough(&self, currency: &str, one: &Money, two: &Money) -> bool {
        let gap = one.minus(two).abs();
        match self.by_currency.get(currency) {
            Some(tolerance) => gap <= *tolerance,
            None => gap.is_zero(),
        }
    }
}
