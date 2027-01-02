//! Deductions: what was taken from employees, with who the payable belongs to (the authority or fund) and the exact version.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn payable_by_owner(deductions: &[(&str, Money)]) -> BTreeMap<String, Money> {
    let mut out = BTreeMap::new();
    for (owner, amount) in deductions {
        let sum = out.remove(*owner).unwrap_or_else(Money::zero);
        out.insert((*owner).to_owned(), sum.plus(amount));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_authority_has_its_own_payable() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = payable_by_owner(&[
            ("tax authority", money("30")),
            ("pension fund", money("12")),
            ("tax authority", money("10")),
        ]);
        assert_eq!(out.get("tax authority"), Some(&money("40")));
    }
}
