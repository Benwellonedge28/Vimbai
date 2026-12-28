#![forbid(unsafe_code)]
//! The identifier the Python services stamped on an answer they did not keep.
//!
//! Several services defaulted an `id` field to a fresh uuid4 and returned it, so a caller could refer back to an
//! answer. A pure arithmetic port has nothing to draw a uuid from, and taking a clock reading in the middle of a
//! reckoning makes the same input answer differently twice. This is one identifier shaped like the uuid4 the services
//! gave, minted in one place so every domain mints it the same way, and left alone once minted.

use crate::primitives::identifiers::{random_key, SystemRandom};

/// A version 4 UUID from the random numbers of the operating system.
///
/// Until 2026-12-27 the digits came from the clock and a counter, so somebody who knew the time could work them out. An identifier
/// that is already stored keeps its old digits.
///
/// # Panics
///
/// When the operating system has no randomness to give. An identifier made from something weaker could be another record's.
pub fn service_id() -> String {
    random_key(&mut SystemRandom).expect("the operating system provides randomness")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_identifier_keeps_the_five_part_shape_and_a_version_four_marker() {
        let id = service_id();
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(parts.len(), 5);
        assert_eq!(parts[0].len(), 8);
        assert_eq!(parts[1].len(), 4);
        assert_eq!(parts[2].len(), 4);
        assert_eq!(parts[3].len(), 4);
        assert_eq!(parts[4].len(), 12);
        assert!(parts[2].starts_with('4'));
        assert!(parts[3].starts_with(['8', '9', 'a', 'b']));
    }
}
