//! Putting an edition together, and refusing one whose parts disagree.

use std::collections::BTreeMap;

use vimbai_common::validation::{WorkBudget, WorkCost};

use super::SchemeEdition;
use crate::concepts::ClassificationConcept;
use crate::identity::ConceptId;
use crate::relationships::{ConceptRelationship, RelationshipType};
use crate::schemes::{ClassificationScheme, Structure};
use crate::traversal::find_cycle;
use crate::ClassificationError;

#[derive(Clone, Debug)]
pub struct EditionBuilder {
    scheme: ClassificationScheme,
    concepts: Vec<ClassificationConcept>,
    relationships: Vec<ConceptRelationship>,
}

impl EditionBuilder {
    pub fn new(scheme: ClassificationScheme) -> Self {
        Self {
            scheme,
            concepts: Vec::new(),
            relationships: Vec::new(),
        }
    }

    #[must_use]
    pub fn concept(mut self, concept: ClassificationConcept) -> Self {
        self.concepts.push(concept);
        self
    }

    #[must_use]
    pub fn relationship(mut self, relationship: ConceptRelationship) -> Self {
        self.relationships.push(relationship);
        self
    }

    /// Each category once, each code once, every relationship between categories of this edition, no category broader than itself,
    /// none in a tree with two broader ones, and none in a flat scheme with any.
    pub fn build(self, budget: &mut WorkBudget) -> Result<SchemeEdition, ClassificationError> {
        let Self {
            scheme,
            mut concepts,
            mut relationships,
        } = self;
        budget.charge_each(concepts.len() + relationships.len(), WorkCost::work(1))?;
        concepts.sort_by(|one, other| one.id().cmp(other.id()));
        let mut by_id = BTreeMap::new();
        let mut by_code = BTreeMap::new();
        for (at, one) in concepts.iter().enumerate() {
            if by_id.insert(one.id().clone(), at).is_some() {
                return Err(ClassificationError::Conflict(format!(
                    "{} is given twice",
                    one.id()
                )));
            }
            if let Some(&other) = by_code.get(one.code().as_str()) {
                let other: &ClassificationConcept = &concepts[other];
                return Err(ClassificationError::Conflict(format!(
                    "the code {} is given to both {} and {}",
                    one.code(),
                    other.id(),
                    one.id()
                )));
            }
            by_code.insert(one.code().as_str().to_owned(), at);
        }
        relationships.sort();
        relationships.dedup();
        let mut broader: BTreeMap<&ConceptId, Vec<&ConceptId>> = BTreeMap::new();
        let mut successor: BTreeMap<&ConceptId, Vec<&ConceptId>> = BTreeMap::new();
        for one in &relationships {
            for end in [&one.from, &one.to] {
                if !by_id.contains_key(end) {
                    return Err(ClassificationError::Unknown(format!(
                        "category {end} in {}",
                        scheme.revision()
                    )));
                }
            }
            match one.kind {
                RelationshipType::Broader => broader.entry(&one.from).or_default().push(&one.to),
                RelationshipType::Successor => {
                    successor.entry(&one.from).or_default().push(&one.to)
                }
                _ => {}
            }
        }
        match scheme.structure() {
            Structure::Flat if !broader.is_empty() => {
                return Err(ClassificationError::Definition(format!(
                    "{} is flat, so no category in it is broader than another",
                    scheme.revision()
                )))
            }
            Structure::Tree => {
                if let Some((one, above)) = broader.iter().find(|(_, above)| above.len() > 1) {
                    return Err(ClassificationError::Definition(format!(
                        "{} is a tree, so {one} cannot be under both {} and {}",
                        scheme.revision(),
                        above[0],
                        above[1]
                    )));
                }
            }
            _ => {}
        }
        find_cycle(&broader, budget)?;
        find_cycle(&successor, budget)?;
        Ok(SchemeEdition {
            scheme,
            concepts,
            relationships,
            by_id,
            by_code,
        })
    }
}
