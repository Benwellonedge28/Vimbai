//! Revenue recognition: a qualified revenue event is measured against what has already been recognised for the same
//! obligation, so delivering the same performance twice does not double the revenue.

use vimbai_common::Money;

/// The revenue to recognise now: progress to date times the price, less what is already recognised. Never below zero
/// from a repeated delivery.
pub fn to_recognise(price: &Money, progress: &Money, recognised_to_date: &Money) -> Money {
    price.times(progress).minus(recognised_to_date).max_zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_delivery_does_not_double_revenue() {
        let price = Money::parse("1000").unwrap();
        let half = Money::parse("0.5").unwrap();
        assert_eq!(
            to_recognise(&price, &half, &Money::zero()),
            Money::parse("500").unwrap()
        );
        assert_eq!(
            to_recognise(&price, &half, &Money::parse("500").unwrap()),
            Money::zero()
        );
    }
}
