//! A ledger reference the ledger owner has not confirmed stays pending, even when the balances match.

use vimbai_books::contracts::ledger_provider::{applied_sequence, LedgerProvider, LedgerState};
use vimbai_books::contracts::{Binding, Outcome, Stage};

use crate::support::*;

struct Unconfirmed;

impl LedgerProvider for Unconfirmed {
    fn state(&self, binding: &Binding) -> Outcome<LedgerState> {
        Outcome::Qualified(LedgerState {
            binding: binding.clone(),
            stage: Stage::Planned,
            last_sequence: 9,
        })
    }
}

#[test]
fn matching_balances_are_not_a_confirmation() {
    assert_eq!(
        applied_sequence(&Unconfirmed, &Binding::new(&book("b"), 1)),
        None
    );
}
