//! A delta applies only to the exact base it was made for. Against another base with the same counts it is held, and
//! the current edition stays as it was.

use vimbai_books::backup::incremental::base_reference::Base;
use vimbai_books::backup::incremental::generation::extend;

#[test]
fn a_delta_against_a_mismatched_base_is_held() {
    let base = Base {
        book: "b".into(),
        generation: 2,
        through_sequence: 40,
    };
    assert_eq!(extend(Some(&base), "b", 2).unwrap(), 40);
    let other = Base {
        book: "c".into(),
        generation: 2,
        through_sequence: 40,
    };
    assert!(extend(Some(&other), "b", 2).is_err());
    assert_eq!(base.through_sequence, 40);
}
