//! A Book's type changes under the same owner, then it moves through its life; a separately created Company has its own
//! history from the start.

use vimbai_books::lifecycle::guards::Revisions;
use vimbai_books::lifecycle::states::LifecycleState;
use vimbai_books::lifecycle::transitions::transition;
use vimbai_books::relationships::relation_type::{classify, Change, RelationType};

#[test]
fn a_type_change_is_the_same_book_moving_through_its_life() {
    assert_eq!(
        classify(true, RelationType::PredecessorSuccessor),
        Change::SameBookNewType
    );
    let revisions = Revisions {
        book: 2,
        scope: 1,
        membership: 1,
    };
    let closed = transition(
        LifecycleState::Active,
        LifecycleState::Closed,
        revisions,
        revisions,
    )
    .unwrap();
    assert!(closed.allows().read);
    assert!(matches!(
        classify(false, RelationType::PredecessorSuccessor),
        Change::NewBook(_)
    ));
}
