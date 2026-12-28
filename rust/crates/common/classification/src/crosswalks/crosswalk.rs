//! Following a mapping, and planning totals in another scheme without counting anything twice.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::identity::SchemeRevisionId;
use crate::registry::ClassificationReference;
use crate::ClassificationError;

use crate::mappings::{ConceptMapping, MappingRelation, Share};

/// What a source category comes to in another edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MappingClaim {
    /// One target, said to be the same thing.
    Settled(ClassificationReference),
    /// Several targets with the share of the source in each, as the mapping's source gave them.
    Weighted(Vec<(ClassificationReference, Share)>),
    /// Targets with no weights, or one that is not the same thing. None is chosen.
    Unresolved(Vec<(ClassificationReference, MappingRelation)>),
    /// The edition holds no mapping of this source. This is not the same as mapping to nothing.
    Unmapped,
}

/// The mappings of `source` into the edition `target`. Mappings are followed one step: a chain is never taken as equivalence.
pub fn crosswalk(
    source: &ClassificationReference,
    target: &SchemeRevisionId,
    mappings: &[ConceptMapping],
    budget: &mut WorkBudget,
) -> Result<MappingClaim, ClassificationError> {
    let mut found: Vec<&ConceptMapping> = Vec::new();
    for one in mappings {
        budget.charge(WorkCost::work(1))?;
        if one.source() == source
            && one
                .targets()
                .first()
                .is_some_and(|(first, _)| &first.revision == target)
        {
            found.push(one);
        }
    }
    let mapping = match found.as_slice() {
        [] => return Ok(MappingClaim::Unmapped),
        [one] => *one,
        _ => {
            return Err(ClassificationError::Conflict(format!(
                "{source} has {} mappings into {target}; one must be chosen before it is used",
                found.len()
            )))
        }
    };
    Ok(match (mapping.targets(), mapping.weights()) {
        ([(only, MappingRelation::Exact)], _) => MappingClaim::Settled(only.clone()),
        (targets, Some(weights)) => MappingClaim::Weighted(
            targets
                .iter()
                .map(|(one, _)| one.clone())
                .zip(weights.iter().copied())
                .collect(),
        ),
        (targets, None) => MappingClaim::Unresolved(targets.to_vec()),
    })
}

/// Subjects placed in source categories, seen in the target edition. A subject goes to a target only when its source maps there
/// settled or with weights; one whose source maps to several targets without weights is kept apart as unresolved and is in no
/// target, so its amount is never counted twice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Projection<S: Ord> {
    pub settled: BTreeMap<ClassificationReference, BTreeSet<S>>,
    pub weighted: BTreeMap<ClassificationReference, BTreeMap<S, Share>>,
    pub unresolved: BTreeMap<S, Vec<(ClassificationReference, MappingRelation)>>,
    pub unmapped: BTreeSet<S>,
}

pub fn project<S: Ord + Clone>(
    placed: &[(S, ClassificationReference)],
    target: &SchemeRevisionId,
    mappings: &[ConceptMapping],
    budget: &mut WorkBudget,
) -> Result<Projection<S>, ClassificationError> {
    let mut answer = Projection {
        settled: BTreeMap::new(),
        weighted: BTreeMap::new(),
        unresolved: BTreeMap::new(),
        unmapped: BTreeSet::new(),
    };
    for (subject, source) in placed {
        match crosswalk(source, target, mappings, budget)? {
            MappingClaim::Settled(one) => {
                answer
                    .settled
                    .entry(one)
                    .or_default()
                    .insert(subject.clone());
            }
            MappingClaim::Weighted(shares) => {
                for (one, share) in shares {
                    answer
                        .weighted
                        .entry(one)
                        .or_default()
                        .insert(subject.clone(), share);
                }
            }
            MappingClaim::Unresolved(candidates) => {
                answer.unresolved.insert(subject.clone(), candidates);
            }
            MappingClaim::Unmapped => {
                answer.unmapped.insert(subject.clone());
            }
        }
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{ConceptId, SchemeId};
    use crate::mappings::WHOLE;

    fn edition(key: &str) -> SchemeRevisionId {
        SchemeRevisionId::new(SchemeId::read(key).expect("a scheme"), "2026").expect("an edition")
    }

    fn at(key: &str, concept: &str) -> ClassificationReference {
        ClassificationReference {
            revision: edition(key),
            concept: ConceptId::new(concept).expect("a concept"),
        }
    }

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost::work(10_000))
    }

    #[test]
    fn one_source_mapped_to_two_targets_without_weights_stays_unresolved_and_is_counted_in_neither()
    {
        let mapping = ConceptMapping::new(
            at("test/x", "a"),
            vec![
                (at("test/y", "b"), MappingRelation::Partial),
                (at("test/y", "c"), MappingRelation::Partial),
            ],
            "a synthetic table",
        )
        .expect("a mapping");
        let claim = crosswalk(
            &at("test/x", "a"),
            &edition("test/y"),
            std::slice::from_ref(&mapping),
            &mut budget(),
        )
        .expect("a claim");
        assert!(
            matches!(claim, MappingClaim::Unresolved(ref both) if both.len() == 2),
            "{claim:?}"
        );
        let seen = project(
            &[("sale-1", at("test/x", "a"))],
            &edition("test/y"),
            &[mapping],
            &mut budget(),
        )
        .expect("a projection");
        assert!(
            seen.settled.is_empty() && seen.weighted.is_empty(),
            "{seen:?}"
        );
        assert_eq!(seen.unresolved.len(), 1);
    }

    #[test]
    fn weights_must_make_one_whole_and_then_each_target_carries_its_share() {
        let targets = vec![
            (at("test/y", "b"), MappingRelation::Partial),
            (at("test/y", "c"), MappingRelation::Partial),
        ];
        let base = ConceptMapping::new(at("test/x", "a"), targets, "a synthetic table")
            .expect("a mapping");
        assert!(base
            .clone()
            .weighted(vec![Share(600_000), Share(300_000)])
            .is_err());
        assert!(base.clone().weighted(vec![WHOLE, Share(0)]).is_err());
        let mapping = base
            .weighted(vec![Share(600_000), Share(400_000)])
            .expect("weighted");
        let seen = project(
            &[("sale-1", at("test/x", "a"))],
            &edition("test/y"),
            &[mapping],
            &mut budget(),
        )
        .expect("a projection");
        assert_eq!(seen.weighted[&at("test/y", "b")]["sale-1"], Share(600_000));
        assert_eq!(seen.weighted[&at("test/y", "c")]["sale-1"], Share(400_000));
        assert!(seen.unresolved.is_empty());
    }

    #[test]
    fn an_exact_mapping_settles_a_missing_one_is_unmapped_and_two_for_one_source_are_refused() {
        let exact = ConceptMapping::new(
            at("test/x", "a"),
            vec![(at("test/y", "b"), MappingRelation::Exact)],
            "a synthetic table",
        )
        .expect("a mapping");
        assert_eq!(
            crosswalk(
                &at("test/x", "a"),
                &edition("test/y"),
                std::slice::from_ref(&exact),
                &mut budget()
            )
            .expect("a claim"),
            MappingClaim::Settled(at("test/y", "b"))
        );
        assert_eq!(
            crosswalk(
                &at("test/x", "z"),
                &edition("test/y"),
                std::slice::from_ref(&exact),
                &mut budget()
            )
            .expect("a claim"),
            MappingClaim::Unmapped
        );
        let close = ConceptMapping::new(
            at("test/x", "a"),
            vec![(at("test/y", "c"), MappingRelation::Close)],
            "another table",
        )
        .expect("a mapping");
        assert!(crosswalk(
            &at("test/x", "a"),
            &edition("test/y"),
            &[exact, close],
            &mut budget()
        )
        .is_err());
    }

    #[test]
    fn a_mapping_into_its_own_edition_or_to_nothing_is_refused() {
        assert!(ConceptMapping::new(
            at("test/x", "a"),
            vec![(at("test/x", "b"), MappingRelation::Exact)],
            "a table"
        )
        .is_err());
        assert!(ConceptMapping::new(at("test/x", "a"), vec![], "a table").is_err());
        assert!(ConceptMapping::new(
            at("test/x", "a"),
            vec![(at("test/y", "b"), MappingRelation::Exact)],
            " "
        )
        .is_err());
    }
}
