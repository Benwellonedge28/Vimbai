//! Two Books of the same profile with their owners swapped: the migration is refused and nothing of the old Books
//! changes.

use vimbai_books::migration::validation::validate;
use vimbai_books::migration::SourceBook;

#[test]
fn swapped_owners_fail_the_migration() {
    let book = |id: &str, owner: &str| SourceBook {
        id: id.into(),
        owner: owner.into(),
        type_or_tier: "household".into(),
    };
    let old = vec![book("a", "rudo"), book("b", "tariro")];
    let kept = old.clone();
    assert!(validate(&old, &[book("a", "tariro"), book("b", "rudo")]).is_err());
    assert_eq!(old, kept);
}
