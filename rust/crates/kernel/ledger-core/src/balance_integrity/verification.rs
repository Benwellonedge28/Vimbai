//! Whether a kept snapshot is what its entries sum to: the same entries covered, and each balance exact. Figures that agree over other
//! entries are a coverage mismatch, not a pass.

use crate::balance_integrity::running_balance::balances_of;
use crate::balance_integrity::snapshot_contract::BalanceSnapshot;
use crate::foundation::errors::LedgerError;
use crate::integrity::hash_chains::Committed;
use crate::model::entry::Entry;

/// `history` is the Book's entries from the first up to and including the snapshot's last.
pub fn verify_snapshot(
    kept: &BalanceSnapshot,
    history: &[(Entry, Committed)],
) -> Result<(), LedgerError> {
    let last = history.last().map(|(_, committed)| committed.digest);
    if last != kept.head() {
        return Err(LedgerError::IncomparableCut);
    }
    let ids: std::collections::BTreeSet<_> =
        history.iter().map(|(entry, _)| entry.id.clone()).collect();
    if &ids != kept.covered() {
        return Err(LedgerError::CoverageMismatch);
    }
    let again = balances_of(history.iter().map(|(entry, _)| entry));
    for key in again.keys().chain(kept.balances().keys()) {
        if again.get(key) != kept.balances().get(key) {
            return Err(LedgerError::BalanceDiscrepancy {
                account: key.account.to_string(),
                currency: key.currency.clone(),
            });
        }
    }
    Ok(())
}
