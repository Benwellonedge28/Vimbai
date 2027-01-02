//! A rotation with no answer from the key owner leaves the old key in use.

use vimbai_books::container::key_envelopes::rewrapping::{successor_in_effect, Rewrap};
use vimbai_books::contracts::Outcome;
use vimbai_books::security::key_rotation::key_in_use;

#[test]
fn no_answer_means_no_rotation() {
    let rewrap = Rewrap {
        original_edition: 1,
        successor_edition: 2,
        owner_result: Outcome::Unresolved("no result".into()),
    };
    assert!(!successor_in_effect(&rewrap));
    assert_eq!(key_in_use("R1", "R2", false), "R1");
}
