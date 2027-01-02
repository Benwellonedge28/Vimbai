//! Checking that an entry balances, by asking the ledger kernel. The kernel decides the arithmetic to the last digit; this only
//! carries its answer, and says nothing about whether the accounts are usable or the caller may post.

use vimbai_common::Money;
use vimbai_ledger_core::validate_money_lines;

use crate::principles::validation_response::ValidationResponse;

pub fn validate(lines: &[(Money, Money)]) -> ValidationResponse {
    let report = validate_money_lines(lines);
    ValidationResponse {
        balances: report.valid,
        evidence_complete: true,
        problems: report
            .errors
            .iter()
            .map(|error| format!("{error:?}"))
            .collect(),
        ..ValidationResponse::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).unwrap()
    }

    #[test]
    fn the_kernel_decides_and_a_cent_out_is_refused() {
        assert!(validate(&[(m("10"), m("0")), (m("0"), m("10"))]).balances);
        let out = validate(&[(m("10"), m("0")), (m("0"), m("9.99"))]);
        assert!(!out.balances);
        assert!(!out.problems.is_empty());
    }
}
