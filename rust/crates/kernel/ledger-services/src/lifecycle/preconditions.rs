//! What must hold before a move: the map allows it, the caller saw the current revision, and a move to posted carries the ledger's
//! receipt.

use crate::lifecycle::lifecycle_policy::needs_receipt;
use crate::lifecycle::state::State;
use crate::lifecycle::state_catalogue::allowed_from;
use crate::lifecycle::transition_result::Outcome;

pub fn check(
    from: State,
    to: State,
    revision: u64,
    seen: u64,
    receipt: Option<&str>,
) -> Option<Outcome> {
    if seen != revision {
        return Some(Outcome::Stale { now: revision });
    }
    if !allowed_from(from.word()).contains(&to.word()) {
        return Some(Outcome::Denied(format!(
            "a {} document cannot become {}",
            from.word(),
            to.word()
        )));
    }
    if needs_receipt(to) && receipt.is_none_or(str::is_empty) {
        return Some(Outcome::Denied(
            "a document is marked posted only with the ledger's receipt".into(),
        ));
    }
    None
}
