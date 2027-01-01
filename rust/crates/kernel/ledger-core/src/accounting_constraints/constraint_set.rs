//! The accounting checks a posting must pass, together: its accounts are open posting accounts in the chart, its restricted funds each
//! balance, and its policy decision is complete.

use std::collections::BTreeMap;

use crate::accounting_constraints::account_constraints::{check_account, ChartAccount};
use crate::accounting_constraints::evidence::PolicyDecision;
use crate::accounting_constraints::fund_constraints::each_fund_balances;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check_constraints(
    entry: &Entry,
    chart: &BTreeMap<String, ChartAccount>,
    decision: Option<&PolicyDecision>,
) -> Result<(), LedgerError> {
    for one in &entry.lines {
        check_account(chart, one.account.as_str())?;
    }
    each_fund_balances(&entry.lines)?;
    if let Some(decision) = decision {
        decision.check_complete()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting_constraints::account_constraints::AccountKind;
    use crate::tests::{entry, line};

    #[test]
    fn a_posting_to_a_closed_account_fails_the_accounting_checks() {
        let open = ChartAccount {
            open: true,
            kind: AccountKind::Posting,
        };
        let mut chart = BTreeMap::from([("cash".to_owned(), open), ("sales".to_owned(), open)]);
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(check_constraints(&one, &chart, None).is_ok());
        chart.insert(
            "sales".into(),
            ChartAccount {
                open: false,
                kind: AccountKind::Posting,
            },
        );
        assert!(check_constraints(&one, &chart, None).is_err());
    }
}
