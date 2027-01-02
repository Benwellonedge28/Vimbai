//! Evaluating the accounting decision that comes with an entry. The kernel checks what it was given and never decides a treatment from
//! the figures alone: an entry with no decision where one is required is refused, not guessed.

use std::collections::BTreeMap;

use crate::accounting_constraints::account_constraints::ChartAccount;
use crate::accounting_constraints::constraint_set::check_constraints;
use crate::accounting_constraints::evidence::PolicyDecision;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn evaluate_treatment(
    entry: &Entry,
    chart: &BTreeMap<String, ChartAccount>,
    decision: Option<&PolicyDecision>,
    decision_required: bool,
) -> Result<(), LedgerError> {
    if decision_required && decision.is_none() {
        return Err(LedgerError::Unreadable {
            what: "the accounting decision this entry needs",
            said: entry.id.to_string(),
        });
    }
    check_constraints(entry, chart, decision)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting_constraints::account_constraints::AccountKind;
    use crate::tests::{entry, line};

    #[test]
    fn a_required_decision_is_never_guessed_from_the_figures() {
        let chart = BTreeMap::from([
            (
                "cash".to_owned(),
                ChartAccount {
                    open: true,
                    kind: AccountKind::Posting,
                },
            ),
            (
                "sales".to_owned(),
                ChartAccount {
                    open: true,
                    kind: AccountKind::Posting,
                },
            ),
        ]);
        let one = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert!(evaluate_treatment(&one, &chart, None, true).is_err());
        assert!(evaluate_treatment(&one, &chart, None, false).is_ok());
    }
}
