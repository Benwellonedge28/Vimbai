//! Reporting readiness: checks that the facts trace, the policy is set and the ledger's receipts are there. A report having
//! been generated proves none of that.

pub fn ready(
    facts_trace: bool,
    policy_set: bool,
    receipts_present: bool,
    _report_exists: bool,
) -> bool {
    facts_trace && policy_set && receipts_present
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generated_report_is_not_readiness() {
        assert!(!ready(false, true, true, true));
        assert!(ready(true, true, true, false));
    }
}
