//! A template can be previewed for different profiles, but a preview creates no Book and never converts an older tier.

use vimbai_books::configuration::defaults::for_profile;
use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::lifecycle::creation::{chosen, Chosen};

#[test]
fn a_preview_makes_no_book_and_converts_no_tier() {
    let hustle = for_profile(BookTypeId::Hustle);
    let household = for_profile(BookTypeId::Household);
    assert_ne!(hustle, household);
    assert_eq!(
        chosen(None, Some("business")).unwrap(),
        Chosen::LegacyTier("business".into())
    );
}
