//! Amounts for the integration tests, parsed once so a mistyped figure fails loudly rather than becoming zero.

use vimbai_common::Money;

pub fn money(text: &str) -> Money {
    Money::parse(text).unwrap_or_else(|_| panic!("{text} is not an amount"))
}
