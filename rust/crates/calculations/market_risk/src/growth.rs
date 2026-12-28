//! Growth without a pause, its logarithm and the normal curve, from amount to amount.
//!
//! The digits of these answers never end. Each is cut after `places`, so the last place can be one too low.

use vimbai_common::numeric::approximation::{
    exponential, natural_logarithm, normal_below, normal_height,
};
use vimbai_common::Money;

use crate::{budget, decimal, one_end};

/// e to that power: `rate` times `years` grows 1 to this much.
pub fn e_to(power: &Money, places: u16) -> Result<Money, String> {
    one_end(exponential(&decimal(power)?, places, &mut budget()))
}

/// The power e has to be raised to. Only an amount above zero has one.
pub fn logarithm(of: &Money, places: u16) -> Result<Money, String> {
    one_end(natural_logarithm(&decimal(of)?, places, &mut budget()))
}

/// The part of a normal curve that lies below `x`.
pub fn below(x: &Money, places: u16) -> Result<Money, String> {
    one_end(normal_below(&decimal(x)?, places, &mut budget()))
}

/// How high the normal curve is at `x`.
pub fn height(x: &Money, places: u16) -> Result<Money, String> {
    one_end(normal_height(&decimal(x)?, places, &mut budget()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("a number")
    }

    /// The expected figures are from Python's decimal module, and for the curve from its printed tables.
    #[test]
    fn known_figures_come_back() {
        let e = "2.71828182845904523536";
        assert_eq!(e_to(&m("1"), 34).unwrap().to_fixed(20), e);
        assert_eq!(e_to(&m("0"), 34).unwrap(), m("1"));
        let two = logarithm(&m("2"), 34).unwrap();
        assert_eq!(two.to_fixed(20), "0.69314718055994530942");
        assert_eq!(below(&m("0"), 34).unwrap(), m("0.5"));
        assert_eq!(below(&m("1.96"), 34).unwrap().to_fixed(10), "0.9750021049");
        assert_eq!(height(&m("0"), 34).unwrap().to_fixed(10), "0.3989422804");
        assert!(logarithm(&m("0"), 34).is_err());
    }
}
