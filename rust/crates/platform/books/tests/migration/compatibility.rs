//! The six profiles and one older Business, read through old and new paths: both keep the original ids and leave the
//! Business unresolved.

use serde_json::json;
use vimbai_books::compatibility::legacy_book::read;
use vimbai_books::foundation::book_type::BookTypeId;

#[test]
fn old_and_new_reads_agree_and_business_stays_unresolved() {
    for profile in BookTypeId::ALL {
        let book = read(&json!({"id": format!("b-{}", profile.id()), "book_type": profile.id(), "book_type_edition": 1, "owner_user_id": "u"})).unwrap();
        assert_eq!(book.descriptor.classification.profile(), Some(profile));
    }
    let business = read(&json!({"id": "old-1", "tier": "business", "owner_user_id": "u"})).unwrap();
    assert_eq!(business.descriptor.id.as_str(), "old-1");
    assert_eq!(business.descriptor.classification.profile(), None);
    assert_eq!(business.legacy_tier(), Some("business"));
}
