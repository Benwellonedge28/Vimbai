//! Settling accrued income: the billed part moves to receivables without recognising the revenue again. Whatever is not
//! matched stays open.

use vimbai_common::Money;

pub fn bill(accrued: &Money, billed: &Money) -> (Money, Money) {
    let moved = if billed.minus(accrued).is_negative() {
        billed.clone()
    } else {
        accrued.clone()
    };
    (moved.clone(), accrued.minus(&moved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unmatched_part_stays_open() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            bill(&money("300"), &money("200")),
            (money("200"), money("100"))
        );
        assert_eq!(
            bill(&money("300"), &money("350")),
            (money("300"), Money::zero())
        );
    }
}
