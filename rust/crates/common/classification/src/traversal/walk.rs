//! The categories above and below one.

use std::collections::BTreeSet;

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::identity::ConceptId;
use crate::registry::SchemeEdition;
use crate::relationships::RelationshipType;
use crate::ClassificationError;

fn walk<'a>(
    edition: &'a SchemeEdition,
    start: &ConceptId,
    up: bool,
    budget: &mut WorkBudget,
) -> Result<Vec<&'a ConceptId>, ClassificationError> {
    edition.concept(start)?;
    let mut found: Vec<&'a ConceptId> = Vec::new();
    let mut seen: BTreeSet<&ConceptId> = BTreeSet::from([start]);
    let mut frontier: Vec<&ConceptId> = vec![start];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for here in frontier {
            for one in edition
                .relationships()
                .iter()
                .filter(|one| one.kind == RelationshipType::Broader)
            {
                budget.charge(WorkCost::work(1))?;
                let (from, to) = if up {
                    (&one.from, &one.to)
                } else {
                    (&one.to, &one.from)
                };
                if from == here && seen.insert(to) {
                    found.push(to);
                    next.push(to);
                }
            }
        }
        frontier = next;
    }
    Ok(found)
}

/// Every broader category, nearest first, each once even when it is reached by two ways.
pub fn ancestors<'a>(
    edition: &'a SchemeEdition,
    concept: &ConceptId,
    budget: &mut WorkBudget,
) -> Result<Vec<&'a ConceptId>, ClassificationError> {
    walk(edition, concept, true, budget)
}

/// Every narrower category, nearest first, each once.
pub fn descendants<'a>(
    edition: &'a SchemeEdition,
    concept: &ConceptId,
    budget: &mut WorkBudget,
) -> Result<Vec<&'a ConceptId>, ClassificationError> {
    walk(edition, concept, false, budget)
}
