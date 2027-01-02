//! Actual less expected, signed, with its size kept apart for the policy to judge.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variance {
    pub currency: String,
    pub signed: Money,
}

impl Variance {
    pub fn between(currency: &str, actual: &Money, expected: &Money) -> Self {
        Self {
            currency: currency.to_owned(),
            signed: actual.minus(expected),
        }
    }

    pub fn magnitude(&self) -> Money {
        self.signed.abs()
    }
}
