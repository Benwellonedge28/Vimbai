//! Which of two versions is later.

use std::cmp::Ordering;

use super::{Version, VersionNumber};
use crate::errors::CompatibilityError;

/// Only versions of one thing, written the same way, have an order. Labels are equal or have none, and so do dotted versions of
/// different lengths: whether 1.2 is 1.2.0 is not for us to guess.
pub fn compare_versions(a: &Version, b: &Version) -> Result<Ordering, CompatibilityError> {
    if a.of != b.of {
        return Err(CompatibilityError::TypeMismatch);
    }
    match (&a.number, &b.number) {
        (VersionNumber::Counter(a), VersionNumber::Counter(b)) => Ok(a.cmp(b)),
        (VersionNumber::Dotted(a), VersionNumber::Dotted(b)) if a.len() == b.len() => Ok(a.cmp(b)),
        (a, b) if a == b => Ok(Ordering::Equal),
        _ => Err(CompatibilityError::UnsupportedCapability),
    }
}
