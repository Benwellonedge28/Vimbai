//! A split keeps every unit of what it splits. The parts are added exactly; whatever is left over is named as a residual to be placed
//! under a stated rule, never dropped into rounding.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Conserved {
    Whole,
    Residual(Money),
}

pub fn conserved(source: &Money, parts: &[Money]) -> Conserved {
    let left = source.minus(&Money::sum(parts));
    if left.is_zero() {
        Conserved::Whole
    } else {
        Conserved::Residual(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_hundred_in_three_parts_of_thirty_three_leaves_one_named() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            conserved(&money("100"), &[money("33"), money("33"), money("33")]),
            Conserved::Residual(money("1"))
        );
        assert_eq!(
            conserved(&money("100"), &[money("33"), money("33"), money("34")]),
            Conserved::Whole
        );
    }
}
