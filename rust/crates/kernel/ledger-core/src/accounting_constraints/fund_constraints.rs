//! For a non-profit's restricted funds: every line tagged with a fund balances within that fund, so money is never moved out of a
//! restriction by a line that happens to balance elsewhere. Releasing a restriction is its own entry, never read into a cash transfer.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::model::line::Line;

pub const FUND_KEY: &str = "fund";

pub fn each_fund_balances(lines: &[Line]) -> Result<(), LedgerError> {
    let mut funds: BTreeMap<(&str, &str), Money> = BTreeMap::new();
    for one in lines {
        let fund = one
            .dimensions
            .get(FUND_KEY)
            .map(String::as_str)
            .unwrap_or("");
        let held = funds
            .entry((fund, one.currency.as_str()))
            .or_insert_with(Money::zero);
        *held = held.plus(&one.debit).minus(&one.credit);
    }
    match funds.into_iter().find(|(_, left)| !left.is_zero()) {
        Some(((fund, currency), _)) => Err(LedgerError::Unbalanced {
            currency: format!("{currency} in fund {fund}"),
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn a_transfer_out_of_a_restricted_fund_that_balances_overall_is_refused() {
        let mut out = line("1", "bank", "0", "50");
        out.dimensions.insert(FUND_KEY.into(), "building".into());
        let into = line("2", "bank", "50", "0");
        assert!(each_fund_balances(&[out.clone(), into]).is_err());
        let mut back = line("2", "bank", "50", "0");
        back.dimensions.insert(FUND_KEY.into(), "building".into());
        assert!(each_fund_balances(&[out, back]).is_ok());
    }
}
