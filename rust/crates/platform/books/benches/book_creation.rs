#![forbid(unsafe_code)]
//! Creating a Book of each of the six profiles. Each creation is checked for its own id and owner first; older tiers
//! are reported apart and never counted as new Books.

mod support;

use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::lifecycle::creation::{chosen, Chosen};

fn main() {
    for profile in BookTypeId::ALL {
        assert_eq!(
            chosen(Some(profile.id()), None).unwrap(),
            Chosen::Profile(profile)
        );
        support::time(&format!("create {}", profile.id()), 1000, || {
            chosen(Some(profile.id()), None)
        });
    }
    assert_eq!(
        chosen(None, Some("business")).unwrap(),
        Chosen::LegacyTier("business".into())
    );
    support::time("create from an older tier", 1000, || {
        chosen(None, Some("business"))
    });
}
