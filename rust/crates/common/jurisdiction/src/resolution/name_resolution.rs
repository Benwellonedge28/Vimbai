//! Which places a name means on a day.

use std::collections::BTreeSet;

use crate::identity::JurisdictionId;
use crate::registry::JurisdictionRegistry;
use crate::temporal::TemporalQuery;

/// Places whose name on the day, in any language, is the words given, and places whose name only contains them. Letters are compared
/// without regard to case. Each list is in the order of the identities, so the same question always gets the same answer, and an empty
/// first list with a full second one says that nothing was called exactly that.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameMatches<'a> {
    pub exact: Vec<&'a JurisdictionId>,
    pub partial: Vec<&'a JurisdictionId>,
}

pub fn find_by_name<'a>(
    register: &'a JurisdictionRegistry,
    words: &str,
    query: TemporalQuery,
) -> NameMatches<'a> {
    let wanted = words.trim().to_lowercase();
    if wanted.is_empty() {
        return NameMatches::default();
    }
    let mut exact = BTreeSet::new();
    let mut partial = BTreeSet::new();
    for place in register.places() {
        let Ok(Some(definition)) = register.in_effect(place, query) else {
            continue;
        };
        for name in definition
            .names()
            .iter()
            .filter(|name| name.period().includes(query.day()))
        {
            let held = name.text().to_lowercase();
            if held == wanted {
                exact.insert(place);
            } else if held.contains(&wanted) {
                partial.insert(place);
            }
        }
    }
    let partial = partial.difference(&exact).copied().collect();
    NameMatches {
        exact: exact.into_iter().collect(),
        partial,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;
    use crate::tests::day;

    #[test]
    fn a_name_means_the_place_that_had_it_on_the_day() {
        let then = find_by_name(bundled(), "swaziland", TemporalQuery::on(day("2010-01-01")));
        assert_eq!(
            then.exact
                .iter()
                .map(|one| one.to_string())
                .collect::<Vec<_>>(),
            ["vimbai/sz"]
        );
        let now = find_by_name(bundled(), "Swaziland", TemporalQuery::on(day("2026-12-28")));
        assert!(
            now.exact.is_empty() && now.partial.is_empty(),
            "the old name is not today's"
        );
        let guinea = find_by_name(bundled(), "guinea", TemporalQuery::on(day("2026-12-28")));
        assert_eq!(guinea.exact.len(), 1);
        assert!(
            guinea.partial.len() >= 3,
            "Equatorial Guinea, Guinea-Bissau and Papua New Guinea contain it"
        );
        assert_eq!(
            find_by_name(bundled(), "  ", TemporalQuery::on(day("2026-12-28"))),
            NameMatches::default()
        );
    }
}
