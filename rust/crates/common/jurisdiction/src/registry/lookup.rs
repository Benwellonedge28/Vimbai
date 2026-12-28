//! Finding the places a code was given to.

use super::JurisdictionRegistry;
use crate::definition::{CodeAssignment, JurisdictionDefinition};

/// A place that had the code, with the assignment that says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeMatch<'a> {
    pub place: &'a JurisdictionDefinition,
    pub held: &'a CodeAssignment,
}

impl JurisdictionRegistry {
    /// Every revision that ever had this code, in any list, written exactly as given.
    pub fn with_code(&self, value: &str) -> Vec<CodeMatch<'_>> {
        self.by_code
            .get(value)
            .into_iter()
            .flatten()
            .map(|&(at, held_at)| {
                let place = &self.definitions[at];
                CodeMatch {
                    place,
                    held: &place.codes()[held_at],
                }
            })
            .collect()
    }
}
