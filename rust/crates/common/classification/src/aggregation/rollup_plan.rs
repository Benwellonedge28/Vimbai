//! Each category with every subject under it, once.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::temporal::CivilDate;
use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::assignments::{AssignmentMethod, ClassificationAssignment, SubjectReference};
use crate::identity::ConceptId;
use crate::registry::SchemeEdition;
use crate::traversal::ancestors;
use crate::ClassificationError;

/// For each category of an edition, the subjects in it or in any narrower category on a day. A subject reached by two ways is in a
/// category once, so its amount is never counted twice there. Subjects in two categories that are not one above the other are named,
/// because adding those two categories together would count them twice. Suggestions are left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RollupPlan {
    pub members: BTreeMap<ConceptId, BTreeSet<SubjectReference>>,
    pub direct: BTreeMap<ConceptId, BTreeSet<SubjectReference>>,
    pub in_several: BTreeSet<SubjectReference>,
}

pub fn rollup_plan(
    edition: &SchemeEdition,
    assignments: &[ClassificationAssignment],
    day: CivilDate,
    budget: &mut WorkBudget,
) -> Result<RollupPlan, ClassificationError> {
    let mut plan = RollupPlan::default();
    for concept in edition.concepts() {
        plan.members.insert(concept.id().clone(), BTreeSet::new());
        plan.direct.insert(concept.id().clone(), BTreeSet::new());
    }
    let mut placed: BTreeMap<&SubjectReference, Vec<&ConceptId>> = BTreeMap::new();
    for one in assignments {
        budget.charge(WorkCost::work(1))?;
        let counts = &one.reference.revision == edition.revision()
            && one.period.includes(day)
            && one.method != AssignmentMethod::Suggested;
        if !counts {
            continue;
        }
        let concept = &one.reference.concept;
        edition.concept(concept)?;
        plan.direct
            .entry(concept.clone())
            .or_default()
            .insert(one.subject.clone());
        plan.members
            .entry(concept.clone())
            .or_default()
            .insert(one.subject.clone());
        for above in ancestors(edition, concept, budget)? {
            plan.members
                .entry(above.clone())
                .or_default()
                .insert(one.subject.clone());
        }
        placed.entry(&one.subject).or_default().push(concept);
    }
    for (subject, concepts) in placed {
        if concepts.len() < 2 {
            continue;
        }
        let mut apart = false;
        for (at, one) in concepts.iter().enumerate() {
            for other in &concepts[at + 1..] {
                let above_one = ancestors(edition, one, budget)?;
                let above_other = ancestors(edition, other, budget)?;
                if one != other && !above_one.contains(other) && !above_other.contains(one) {
                    apart = true;
                }
            }
        }
        if apart {
            plan.in_several.insert(subject.clone());
        }
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assignments::Period;
    use crate::registry::tests::{budget, concept, edition, id};
    use crate::schemes::Structure;
    use crate::tests::day;

    #[test]
    fn a_subject_reached_by_two_ways_is_in_a_category_once_and_one_in_two_places_is_named() {
        let all = vec![
            concept("assets", "1", "Assets"),
            concept("current", "11", "Current"),
            concept("cash", "111", "Cash"),
            concept("liquid", "9", "Liquid"),
        ];
        let groups = edition(
            "test/g",
            "1",
            Structure::Graph,
            all,
            &[
                ("current", "assets"),
                ("cash", "current"),
                ("cash", "liquid"),
                ("liquid", "assets"),
            ],
        )
        .expect("an edition");
        let put = |subject: &str, key: &str, from: Option<&str>| ClassificationAssignment {
            subject: SubjectReference::new(subject).expect("a subject"),
            reference: groups.reference(&id(key)).expect("a reference"),
            method: AssignmentMethod::Manual,
            period: Period::new(from.map(day), None).expect("a period"),
        };
        let placed = [
            put("account/1000", "cash", None),
            put("account/1200", "current", Some("2027-01-01")),
            put("account/1300", "current", None),
            put("account/1300", "liquid", None),
        ];
        let plan = rollup_plan(&groups, &placed, day("2026-12-28"), &mut budget()).expect("a plan");
        let names = |key: &str| {
            plan.members[&id(key)]
                .iter()
                .map(|one| one.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names("assets"),
            ["account/1000", "account/1300"],
            "each subject once, and 1200 not yet"
        );
        assert_eq!(names("liquid"), ["account/1000", "account/1300"]);
        assert_eq!(
            plan.in_several
                .iter()
                .map(|one| one.to_string())
                .collect::<Vec<_>>(),
            ["account/1300"]
        );
        assert!(plan.direct[&id("assets")].is_empty());
    }
}
