//! Two rotations proposed from the same key, neither confirmed: both stay unconfirmed and the original key stays in use.

use vimbai_books::container::key_envelopes::rewrapping::{successor_in_effect, Rewrap};
use vimbai_books::contracts::Outcome;

#[test]
fn two_unconfirmed_successors_replace_nothing() {
    let one = Rewrap {
        original_edition: 1,
        successor_edition: 2,
        owner_result: Outcome::Unresolved("pending".into()),
    };
    let two = Rewrap {
        original_edition: 1,
        successor_edition: 2,
        owner_result: Outcome::Unresolved("pending".into()),
    };
    assert!(!successor_in_effect(&one) && !successor_in_effect(&two));
}
