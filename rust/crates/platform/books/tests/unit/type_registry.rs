//! All six profiles load with the older Business and Nonprofit. An older tier that could be several types stays
//! unresolved; it is never given a type the registry made up, and never dropped.

use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::types::compatibility::candidates;

#[test]
fn ambiguous_tiers_stay_unresolved() {
    assert_eq!(BookTypeId::ALL.len(), 6);
    let business = candidates("business").unwrap();
    assert!(business.len() > 1);
    assert!(business.iter().all(|one| BookTypeId::ALL.contains(one)));
    assert!(candidates("nonprofit").is_ok());
}
