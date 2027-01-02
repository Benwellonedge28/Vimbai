//! Checking the envelope of a protected container: readable header, coverage of manifest and segments, and key slots.

use super::Check;
use crate::container::envelope::header::Header;
use crate::container::envelope::key_slots::Slot;
use crate::container::envelope::validation;

pub fn check(header: &Header, slots: &[Slot]) -> Check {
    Check::from(
        "envelope",
        validation::check(header, slots).map_err(|error| error.message().to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_envelope_with_no_slots_fails() {
        assert!(!check(&Header::new(&["manifest", "segments"]), &[]).passed);
    }
}
