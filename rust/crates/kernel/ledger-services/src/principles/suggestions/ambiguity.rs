//! Words that fit more than one template keep every fit, each with why, for a person to choose. None is taken because it came first.

use crate::principles::suggestions::candidate::Suggested;

pub fn needs_a_choice(found: &[Suggested]) -> bool {
    found.len() > 1
}
