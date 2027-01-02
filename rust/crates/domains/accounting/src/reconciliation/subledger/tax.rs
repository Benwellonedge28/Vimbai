//! Tax sub-ledger: assessed and applied tax effects compared by obligation and authority revision. A filing's status is
//! not a journal in the tax ledger.

pub fn applied_effect(filing_acknowledged: bool, ledger_reference: Option<&str>) -> Option<String> {
    let _ = filing_acknowledged;
    ledger_reference.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_acknowledged_filing_is_not_an_applied_effect() {
        assert_eq!(applied_effect(true, None), None);
        assert_eq!(
            applied_effect(false, Some("je-tax-1")),
            Some("je-tax-1".into())
        );
    }
}
