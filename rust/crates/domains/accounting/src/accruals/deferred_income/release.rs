//! Releasing deferred income: debit deferred income and credit revenue only up to what remains, and only for newly
//! satisfied performance.

use vimbai_common::Money;

pub fn release(remaining: &Money, newly_satisfied: &Money) -> Money {
    if newly_satisfied.minus(remaining).is_negative() {
        newly_satisfied.clone()
    } else {
        remaining.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_never_exceeds_what_remains() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(release(&money("600"), &money("300")), money("300"));
        assert_eq!(release(&money("200"), &money("300")), money("200"));
    }
}
