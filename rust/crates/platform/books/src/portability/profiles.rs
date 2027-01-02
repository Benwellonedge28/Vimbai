//! Which Book types a package may carry and how: all six profiles, and older Books with their tier as written. The
//! receiving side reads the type; it never guesses one.

use crate::container::format::profile;
use crate::foundation::book_type::Classification;

pub fn round_trips(classification: &Classification) -> bool {
    &profile::read(&profile::write(classification)) == classification
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;

    #[test]
    fn every_type_and_tier_travels_as_it_is() {
        for profile in BookTypeId::ALL {
            assert!(round_trips(&Classification::Resolved {
                profile,
                edition: 1
            }));
        }
        for tier in ["personal", "household", "group", "business", "nonprofit"] {
            assert!(round_trips(&Classification::Unresolved {
                legacy_tier: Some(tier.into())
            }));
        }
    }
}
