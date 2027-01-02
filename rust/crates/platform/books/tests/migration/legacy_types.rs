//! Business and Nonprofit come across beside the six profiles as they were written, and no name or count maps them to a
//! current type.

use vimbai_books::compatibility::legacy_tiers::{is_launch_profile, read, write};
use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::migration::report::report;

#[test]
fn older_types_are_kept_and_never_guessed() {
    for tier in ["business", "nonprofit"] {
        assert_eq!(write(&read(tier)), tier);
        assert!(BookTypeId::ALL
            .iter()
            .all(|profile| !is_launch_profile(&read(tier), *profile)));
    }
    let mut all: Vec<&str> = BookTypeId::ALL.iter().map(|profile| profile.id()).collect();
    all.extend(["business", "nonprofit"]);
    let counts = report(&all);
    assert_eq!(counts["unmapped:business"], 1);
    assert_eq!(counts["unmapped:nonprofit"], 1);
}
