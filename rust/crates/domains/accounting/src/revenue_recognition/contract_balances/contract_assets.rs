//! Contract assets: a conditional right to consideration for work done. It becomes a receivable only on approved
//! evidence that the right is now unconditional; no invoice or receipt is invented for it.

use vimbai_common::Money;

pub fn reclassify(
    contract_asset: &Money,
    unconditional_evidence: bool,
) -> Result<(Money, Money), String> {
    if !unconditional_evidence {
        return Err("The right is still conditional.".into());
    }
    Ok((Money::zero(), contract_asset.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reclassification_needs_evidence() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(reclassify(&money("300"), false).is_err());
        assert_eq!(
            reclassify(&money("300"), true).unwrap(),
            (Money::zero(), money("300"))
        );
    }
}
