//! Payables: supplier bills, adjustments and applied settlements are checked against the creditors control account, and an
//! unmatched supplier is shown, not hidden.

use vimbai_common::Money;

pub fn unmatched<'a>(suppliers: &[(&'a str, Money, Money)]) -> Vec<&'a str> {
    suppliers
        .iter()
        .filter(|(_, detail, control_share)| detail != control_share)
        .map(|(supplier, _, _)| *supplier)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmatched_supplier_is_named() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            unmatched(&[
                ("a", money("10"), money("10")),
                ("b", money("5"), money("7"))
            ]),
            vec!["b"]
        );
    }
}
