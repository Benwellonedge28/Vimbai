//! A checked edition of a scheme, and the register of editions.

use std::collections::BTreeMap;
use std::fmt;

use crate::concepts::ClassificationConcept;
use crate::identity::{ConceptId, SchemeId, SchemeRevisionId};
use crate::relationships::ConceptRelationship;
use crate::schemes::ClassificationScheme;
use crate::ClassificationError;

/// A whole reference to a category: the scheme, its edition and the category. A code alone is not enough, because codes repeat.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClassificationReference {
    pub revision: SchemeRevisionId,
    pub concept: ConceptId,
}

impl fmt::Display for ClassificationReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.revision, self.concept)
    }
}

/// One edition of a scheme with its categories and relationships, checked together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemeEdition {
    pub(super) scheme: ClassificationScheme,
    pub(super) concepts: Vec<ClassificationConcept>,
    pub(super) relationships: Vec<ConceptRelationship>,
    pub(super) by_id: BTreeMap<ConceptId, usize>,
    pub(super) by_code: BTreeMap<String, usize>,
}

impl SchemeEdition {
    pub fn scheme(&self) -> &ClassificationScheme {
        &self.scheme
    }

    pub fn revision(&self) -> &SchemeRevisionId {
        self.scheme.revision()
    }

    /// In the order of their identities.
    pub fn concepts(&self) -> &[ClassificationConcept] {
        &self.concepts
    }

    pub fn relationships(&self) -> &[ConceptRelationship] {
        &self.relationships
    }

    pub fn concept(&self, id: &ConceptId) -> Result<&ClassificationConcept, ClassificationError> {
        self.by_id
            .get(id)
            .map(|&at| &self.concepts[at])
            .ok_or_else(|| {
                ClassificationError::Unknown(format!("category {id} in {}", self.revision()))
            })
    }

    pub fn with_code(&self, code: &str) -> Option<&ClassificationConcept> {
        self.by_code.get(code).map(|&at| &self.concepts[at])
    }

    pub fn reference(
        &self,
        id: &ConceptId,
    ) -> Result<ClassificationReference, ClassificationError> {
        self.concept(id)?;
        Ok(ClassificationReference {
            revision: self.revision().clone(),
            concept: id.clone(),
        })
    }
}

/// Every edition of every scheme it was given. Adding one makes another register.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClassificationRegistry {
    pub(super) editions: BTreeMap<SchemeRevisionId, SchemeEdition>,
}

impl ClassificationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// A register with this edition beside the others. The same edition of a scheme given twice with different contents is refused.
    pub fn with(&self, edition: SchemeEdition) -> Result<Self, ClassificationError> {
        let mut next = self.clone();
        if let Some(held) = next.editions.get(edition.revision()) {
            if held != &edition {
                return Err(ClassificationError::Conflict(format!(
                    "{} is given twice, and the two say different things",
                    edition.revision()
                )));
            }
        }
        next.editions.insert(edition.revision().clone(), edition);
        Ok(next)
    }

    pub fn editions(&self) -> impl Iterator<Item = &SchemeEdition> {
        self.editions.values()
    }

    pub fn edition(
        &self,
        revision: &SchemeRevisionId,
    ) -> Result<&SchemeEdition, ClassificationError> {
        self.editions
            .get(revision)
            .ok_or_else(|| ClassificationError::EditionUnavailable(revision.to_string()))
    }

    pub fn editions_of<'a>(
        &'a self,
        scheme: &'a SchemeId,
    ) -> impl Iterator<Item = &'a SchemeEdition> + 'a {
        self.editions
            .values()
            .filter(move |one| one.revision().scheme() == scheme)
    }

    /// The category a reference names, when its scheme's source has been checked. A category of an unchecked scheme is refused, with
    /// the reference kept for whoever wants to check it.
    pub fn qualify(
        &self,
        reference: &ClassificationReference,
    ) -> Result<&ClassificationConcept, ClassificationError> {
        let edition = self.edition(&reference.revision)?;
        let concept = edition.concept(&reference.concept)?;
        if !edition.scheme().is_verified() {
            return Err(ClassificationError::Unverified(format!(
                "{reference} comes from {}, which has not been checked against its source",
                edition.scheme().source()
            )));
        }
        Ok(concept)
    }
}
