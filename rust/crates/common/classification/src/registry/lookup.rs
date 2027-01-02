//! Finding the category a code means.

use super::{ClassificationReference, ClassificationRegistry};
use crate::identity::SchemeId;
use crate::ClassificationError;

/// A code as given, with the scheme and edition when the caller knows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeQuery {
    pub code: String,
    pub scheme: Option<SchemeId>,
    pub edition: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeLookup {
    Resolved(ClassificationReference),
    /// The code is in several schemes or editions. Name the scheme and edition to choose; none is chosen here.
    MultipleCandidates(Vec<ClassificationReference>),
    Unknown,
}

impl ClassificationRegistry {
    /// Every category with this exact code in the schemes and editions asked. A scheme or edition that is not here is an error.
    pub fn lookup(&self, query: &CodeQuery) -> Result<CodeLookup, ClassificationError> {
        if let Some(scheme) = &query.scheme {
            let held = self.editions_of(scheme).any(|one| {
                query
                    .edition
                    .as_deref()
                    .is_none_or(|edition| one.revision().edition() == edition)
            });
            if !held {
                let edition = query
                    .edition
                    .as_deref()
                    .map_or_else(String::new, |edition| format!("@{edition}"));
                return Err(ClassificationError::EditionUnavailable(format!(
                    "{scheme}{edition}"
                )));
            }
        }
        let mut found: Vec<ClassificationReference> = self
            .editions()
            .filter(|one| {
                query
                    .scheme
                    .as_ref()
                    .is_none_or(|scheme| one.revision().scheme() == scheme)
            })
            .filter(|one| {
                query
                    .edition
                    .as_deref()
                    .is_none_or(|edition| one.revision().edition() == edition)
            })
            .filter_map(|one| {
                one.with_code(&query.code)
                    .map(|concept| ClassificationReference {
                        revision: one.revision().clone(),
                        concept: concept.id().clone(),
                    })
            })
            .collect();
        found.sort();
        Ok(match found.len() {
            0 => CodeLookup::Unknown,
            1 => CodeLookup::Resolved(found.remove(0)),
            _ => CodeLookup::MultipleCandidates(found),
        })
    }
}
