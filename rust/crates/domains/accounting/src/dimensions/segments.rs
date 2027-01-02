//! Segments: effective partitions and eliminations that can be traced. Reporting across segments never changes a child
//! ledger, and an earlier report reads the segment edition it used.

use vimbai_common::Money;

pub fn segment_total(children: &[Money], eliminations: &[Money]) -> Money {
    let gross = children
        .iter()
        .fold(Money::zero(), |sum, amount| sum.plus(amount));
    eliminations
        .iter()
        .fold(gross, |sum, elimination| sum.minus(elimination))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eliminations_come_off_the_total_not_the_children() {
        let money = |text: &str| Money::parse(text).unwrap();
        let children = vec![money("100"), money("50")];
        assert_eq!(segment_total(&children, &[money("20")]), money("130"));
        assert_eq!(children[0], money("100"));
    }
}
