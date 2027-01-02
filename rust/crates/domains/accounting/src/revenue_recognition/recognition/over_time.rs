//! Recognition over time: the approved progress to date gives the cumulative revenue, and only the exact increase over what
//! is already recognised is new.

use vimbai_common::Money;

pub fn delta(price: &Money, progress: &Money, recognised_to_date: &Money) -> Money {
    price.times(progress).minus(recognised_to_date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_increase_is_new() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            delta(&money("1200"), &money("0.75"), &money("500")),
            money("400")
        );
    }
}
