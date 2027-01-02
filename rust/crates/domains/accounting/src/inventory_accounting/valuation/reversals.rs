//! Reversing a write-down: the restoration is capped at what is still unreversed, and the original journal keeps its
//! identity.

use vimbai_common::Money;

pub fn restore(unreversed: &Money, recovery: &Money) -> Money {
    if recovery.minus(unreversed).is_negative() {
        recovery.clone()
    } else {
        unreversed.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoration_is_capped() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(restore(&money("20"), &money("35")), money("20"));
        assert_eq!(restore(&money("20"), &money("5")), money("5"));
    }
}
