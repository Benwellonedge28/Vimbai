//! Temporary differences: the carrying amount and the tax base of one scoped item are compared under the policy in force at
//! that time.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Difference {
    Taxable(Money),
    Deductible(Money),
    None,
}

pub fn difference(is_asset: bool, carrying: &Money, tax_base: &Money) -> Difference {
    let gap = if is_asset {
        carrying.minus(tax_base)
    } else {
        tax_base.minus(carrying)
    };
    if gap.is_zero() {
        Difference::None
    } else if gap.is_negative() {
        Difference::Deductible(gap.abs())
    } else {
        Difference::Taxable(gap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faster_tax_depreciation_gives_a_taxable_difference() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            difference(true, &money("800"), &money("600")),
            Difference::Taxable(money("200"))
        );
        assert_eq!(
            difference(false, &money("100"), &money("0")),
            Difference::Deductible(money("100"))
        );
    }
}
