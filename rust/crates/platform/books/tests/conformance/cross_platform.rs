//! A Hustle Book at edition 4 is the same Hustle Book at edition 4 whatever language its name is shown in.

use vimbai_books::container::format::profile;
use vimbai_books::foundation::book_type::{BookTypeId, Classification};

#[test]
fn the_profile_and_edition_survive_any_display_language() {
    let hustle = Classification::Resolved {
        profile: BookTypeId::Hustle,
        edition: 4,
    };
    let written = profile::write(&hustle);
    assert_eq!(written["book_type"], "vimbai.book.hustle");
    assert_eq!(profile::read(&written), hustle);
}
