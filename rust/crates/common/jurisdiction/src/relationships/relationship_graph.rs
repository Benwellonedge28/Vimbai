//! Walking from a place to what holds it, and checking that nothing holds itself.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::temporal::CivilDate;
use vimbai_common::validation::{WorkBudget, WorkCost};

use super::{Relationship, RelationshipKind};
use crate::identity::JurisdictionId;
use crate::temporal::TemporalQuery;
use crate::JurisdictionError;

/// A place that holds another on a day, with the relationships that lead to it, nearest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holding<'a> {
    pub holder: &'a JurisdictionId,
    pub path: Vec<&'a Relationship>,
}

/// Every place that holds this one on the day asked, directly or through others, nearest first. A place that leaves out this one or
/// a place on the way to it is not among them, and neither is anything that holds this one only through it.
pub fn holders<'a>(
    relationships: &'a [Relationship],
    place: &JurisdictionId,
    query: TemporalQuery,
    budget: &mut WorkBudget,
) -> Result<Vec<Holding<'a>>, JurisdictionError> {
    let seen: Vec<&Relationship> = relationships
        .iter()
        .filter(|one| one.seen_by(query))
        .collect();
    budget.charge_each(seen.len(), WorkCost::work(1))?;
    let excluded = |holder: &JurisdictionId, below: &[&JurisdictionId]| {
        seen.iter().any(|one| {
            one.kind() == RelationshipKind::Excludes
                && one.from() == holder
                && below.contains(&one.to())
        })
    };
    let mut found: Vec<Holding<'a>> = Vec::new();
    let mut reached: BTreeSet<&JurisdictionId> = BTreeSet::from([place]);
    let mut frontier: Vec<(Vec<&JurisdictionId>, Vec<&'a Relationship>)> =
        vec![(vec![place], Vec::new())];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (chain, path) in frontier {
            let below = *chain.last().unwrap_or(&place);
            for &one in &seen {
                budget.charge(WorkCost::work(1))?;
                let holder = match one.kind().holding() {
                    Some(true) if one.from() == below => one.to(),
                    Some(false) if one.to() == below => one.from(),
                    _ => continue,
                };
                if excluded(holder, &chain) || !reached.insert(holder) {
                    continue;
                }
                let mut path = path.clone();
                path.push(one);
                let mut chain = chain.clone();
                chain.push(holder);
                found.push(Holding {
                    holder,
                    path: path.clone(),
                });
                next.push((chain, path));
            }
        }
        frontier = next;
    }
    Ok(found)
}

/// The places that share ground with this one on the day, with the relationship that says so. Neither holds the other.
pub fn overlapping<'a>(
    relationships: &'a [Relationship],
    place: &JurisdictionId,
    query: TemporalQuery,
) -> Vec<(&'a JurisdictionId, &'a Relationship)> {
    relationships
        .iter()
        .filter(|one| one.kind() == RelationshipKind::Overlaps && one.seen_by(query))
        .filter_map(|one| {
            if one.from() == place {
                Some((one.to(), one))
            } else if one.to() == place {
                Some((one.from(), one))
            } else {
                None
            }
        })
        .collect()
}

/// The places this one took over from, as the register knows it. Succession is not limited to a day: it is how the past is reached.
pub fn predecessors<'a>(
    relationships: &'a [Relationship],
    place: &JurisdictionId,
    query: TemporalQuery,
) -> Vec<&'a Relationship> {
    relationships
        .iter()
        .filter(|one| {
            one.kind() == RelationshipKind::Succeeds
                && one.from() == place
                && query.knows(one.known_period())
        })
        .collect()
}

/// The places that took over from this one.
pub fn successors<'a>(
    relationships: &'a [Relationship],
    place: &JurisdictionId,
    query: TemporalQuery,
) -> Vec<&'a Relationship> {
    relationships
        .iter()
        .filter(|one| {
            one.kind() == RelationshipKind::Succeeds
                && one.to() == place
                && query.knows(one.known_period())
        })
        .collect()
}

/// Every day on which a cycle could first appear: the first day of each relationship, and a day before any of them.
fn days_to_check(
    relationships: &[Relationship],
    first: impl Fn(&Relationship) -> Option<CivilDate>,
) -> BTreeSet<Option<CivilDate>> {
    let mut days: BTreeSet<Option<CivilDate>> = relationships.iter().map(first).collect();
    days.insert(None);
    days
}

/// Refuses a set of relationships in which a place would hold itself, would take over from itself, or would delegate to itself
/// through others, on any day and as known on any day. Places that overlap or are associated may point at each other freely.
pub fn check_graph(
    relationships: &[Relationship],
    budget: &mut WorkBudget,
) -> Result<(), JurisdictionError> {
    let earliest = CivilDate::new(1, 1, 1)
        .map_err(|error| JurisdictionError::Definition(error.to_string()))?;
    let effective_days = days_to_check(relationships, |one| one.period().from());
    let known_days = days_to_check(relationships, |one| one.known_period().recorded());
    for &known in &known_days {
        for &on in &effective_days {
            let query =
                TemporalQuery::on(on.unwrap_or(earliest)).as_known_on(known.unwrap_or(earliest));
            check_on(relationships, query, budget)?;
        }
    }
    for &on in &effective_days {
        check_on(
            relationships,
            TemporalQuery::on(on.unwrap_or(earliest)),
            budget,
        )?;
    }
    Ok(())
}

/// Where an edge of one family goes, when the relationship is one of that family.
type Edge = fn(&Relationship) -> Option<(&JurisdictionId, &JurisdictionId)>;

fn check_on(
    relationships: &[Relationship],
    query: TemporalQuery,
    budget: &mut WorkBudget,
) -> Result<(), JurisdictionError> {
    // each family of edges is checked on its own: up to the holder, to the predecessor, to the one delegated to
    let families: [Edge; 3] = [
        |one| match one.kind().holding() {
            Some(true) => Some((one.from(), one.to())),
            Some(false) => Some((one.to(), one.from())),
            None => None,
        },
        |one| (one.kind() == RelationshipKind::Succeeds).then(|| (one.from(), one.to())),
        |one| (one.kind() == RelationshipKind::DelegatesTo).then(|| (one.from(), one.to())),
    ];
    for edge in families {
        let mut next: BTreeMap<&JurisdictionId, Vec<&JurisdictionId>> = BTreeMap::new();
        for one in relationships.iter().filter(|one| one.seen_by(query)) {
            budget.charge(WorkCost::work(1))?;
            if let Some((from, to)) = edge(one) {
                next.entry(from).or_default().push(to);
            }
        }
        find_cycle(&next, budget)?;
    }
    Ok(())
}

/// Depth first, without recursion, so a long chain cannot exhaust the stack.
fn find_cycle(
    next: &BTreeMap<&JurisdictionId, Vec<&JurisdictionId>>,
    budget: &mut WorkBudget,
) -> Result<(), JurisdictionError> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Open,
        Done,
    }
    let mut marks: BTreeMap<&JurisdictionId, Mark> = BTreeMap::new();
    for &start in next.keys() {
        if marks.contains_key(start) {
            continue;
        }
        let mut stack: Vec<(&JurisdictionId, usize)> = vec![(start, 0)];
        marks.insert(start, Mark::Open);
        while let Some(&mut (place, ref mut at)) = stack.last_mut() {
            budget.charge(WorkCost::work(1))?;
            let onward = next.get(place).map_or(&[][..], Vec::as_slice);
            if let Some(&target) = onward.get(*at) {
                *at += 1;
                match marks.get(target) {
                    Some(Mark::Open) => {
                        let from = stack
                            .iter()
                            .position(|(one, _)| *one == target)
                            .unwrap_or(0);
                        let mut cycle: Vec<String> = stack[from..]
                            .iter()
                            .map(|(one, _)| one.to_string())
                            .collect();
                        cycle.push(target.to_string());
                        return Err(JurisdictionError::Cycle(cycle));
                    }
                    Some(Mark::Done) => {}
                    None => {
                        marks.insert(target, Mark::Open);
                        stack.push((target, 0));
                    }
                }
            } else {
                marks.insert(place, Mark::Done);
                stack.pop();
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provenance::SourceReference;
    use crate::temporal::EffectivePeriod;
    use crate::tests::day;

    fn place(key: &str) -> JurisdictionId {
        JurisdictionId::read(&format!("test/{key}")).expect("an identity")
    }

    fn link(from: &str, kind: RelationshipKind, to: &str, since: Option<&str>) -> Relationship {
        let period = EffectivePeriod::new(since.map(day), None).expect("a period");
        let source = SourceReference::new("a test").expect("a source");
        Relationship::new(place(from), kind, place(to), period, source).expect("a relationship")
    }

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost::work(100_000))
    }

    use RelationshipKind::{AppliesWithin, Contains, Excludes, MemberOf, Overlaps, Succeeds};

    #[test]
    fn a_district_is_held_by_its_province_its_country_and_the_union_the_country_joined() {
        let links = [
            link("country", Contains, "province", None),
            link("province", Contains, "district", None),
            link("country", MemberOf, "union", Some("1992-08-17")),
            link("tax-area", AppliesWithin, "country", None),
        ];
        let holders_on = |on: &str| -> Vec<String> {
            holders(
                &links,
                &place("district"),
                TemporalQuery::on(day(on)),
                &mut budget(),
            )
            .expect("holders")
            .into_iter()
            .map(|one| format!("{} via {}", one.holder, one.path.len()))
            .collect()
        };
        assert_eq!(
            holders_on("1990-01-01"),
            ["test/province via 1", "test/country via 2"]
        );
        assert_eq!(
            holders_on("2026-12-28"),
            [
                "test/province via 1",
                "test/country via 2",
                "test/union via 3"
            ]
        );
        // a tax area that lies within the country does not hold the district
        let country_holders = holders(
            &links,
            &place("tax-area"),
            TemporalQuery::on(day("2026-12-28")),
            &mut budget(),
        )
        .expect("holders");
        assert_eq!(
            country_holders
                .iter()
                .map(|one| one.holder.to_string())
                .collect::<Vec<_>>(),
            ["test/country", "test/union"]
        );
    }

    #[test]
    fn a_place_left_out_is_not_held_by_what_leaves_it_out() {
        let links = [
            link("country", Contains, "island", None),
            link("country", MemberOf, "customs-union", None),
            link("customs-union", Excludes, "island", None),
        ];
        let found = holders(
            &links,
            &place("island"),
            TemporalQuery::on(day("2026-12-28")),
            &mut budget(),
        )
        .expect("holders");
        assert_eq!(
            found
                .iter()
                .map(|one| one.holder.to_string())
                .collect::<Vec<_>>(),
            ["test/country"]
        );
    }

    #[test]
    fn places_may_overlap_each_other_but_may_not_hold_each_other() {
        let mutual = [
            link("a", Overlaps, "b", None),
            link("b", Overlaps, "a", None),
        ];
        assert!(check_graph(&mutual, &mut budget()).is_ok());
        assert_eq!(
            overlapping(&mutual, &place("a"), TemporalQuery::on(day("2026-01-01"))).len(),
            2
        );

        // b is in a, a is a member of c, and c would be a member of b
        let held = [
            link("a", Contains, "b", None),
            link("a", MemberOf, "c", None),
            link("c", MemberOf, "b", None),
        ];
        assert!(matches!(
            check_graph(&held, &mut budget()),
            Err(JurisdictionError::Cycle(_))
        ));
    }

    #[test]
    fn a_cycle_that_appears_only_later_is_found() {
        let links = [
            link("a", Contains, "b", None),
            link("b", Contains, "a", Some("2030-01-01")),
        ];
        assert!(matches!(
            check_graph(&links, &mut budget()),
            Err(JurisdictionError::Cycle(_))
        ));
        let apart = [
            link("a", Contains, "b", None),
            Relationship::new(
                place("b"),
                Contains,
                place("a"),
                EffectivePeriod::new(Some(day("2030-01-01")), None).expect("a period"),
                SourceReference::new("a test").expect("a source"),
            )
            .expect("a relationship"),
        ];
        assert!(check_graph(&apart, &mut budget()).is_err());
        let one_after_the_other = [
            Relationship::new(
                place("a"),
                Contains,
                place("b"),
                EffectivePeriod::new(None, Some(day("2030-01-01"))).expect("a period"),
                SourceReference::new("a test").expect("a source"),
            )
            .expect("a relationship"),
            link("b", Contains, "a", Some("2030-01-01")),
        ];
        assert!(
            check_graph(&one_after_the_other, &mut budget()).is_ok(),
            "never both on one day"
        );
    }

    #[test]
    fn a_place_cannot_take_over_from_itself_through_others() {
        let links = [
            link("b", Succeeds, "a", None),
            link("c", Succeeds, "b", None),
            link("a", Succeeds, "c", None),
        ];
        assert!(matches!(
            check_graph(&links, &mut budget()),
            Err(JurisdictionError::Cycle(_))
        ));
    }

    #[test]
    fn a_small_budget_stops_the_walk() {
        let links = [
            link("country", Contains, "province", None),
            link("province", Contains, "district", None),
        ];
        let mut small = WorkBudget::new(WorkCost::work(2));
        assert!(matches!(
            holders(
                &links,
                &place("district"),
                TemporalQuery::on(day("2026-01-01")),
                &mut small
            ),
            Err(JurisdictionError::Resource(_))
        ));
    }
}
