//! Which places apply to a business on a day.

use vimbai_common::validation::WorkBudget;

use crate::authorities::AuthorityDefinition;
use crate::context::{ContextEntry, ContextKind, JurisdictionContext};
use crate::definition::JurisdictionDefinition;
use crate::identity::JurisdictionId;
use crate::recognition::RecognitionClaim;
use crate::registry::JurisdictionRegistry;
use crate::relationships::{holders, overlapping, Holding, Relationship};
use crate::temporal::TemporalQuery;
use crate::JurisdictionError;

/// A place named in a context, as the register knows it on the day, with what holds it and what overlaps it.
#[derive(Clone, Debug)]
pub struct PlaceOnDay<'a> {
    pub entry: &'a ContextEntry,
    /// `None` when the place did not exist on that day: it is still shown, because the business named it.
    pub definition: Option<&'a JurisdictionDefinition>,
    /// The revision to name it by when it did not exist on that day.
    pub last_known: Option<&'a JurisdictionDefinition>,
    pub holders: Vec<Holding<'a>>,
    pub overlaps: Vec<(&'a JurisdictionId, &'a Relationship)>,
    /// The authorities of the place and of every place that holds it, on that day, nearest first.
    pub authorities: Vec<&'a AuthorityDefinition>,
    /// Every position taken on the place that day, side by side and never settled.
    pub claims: Vec<&'a RecognitionClaim>,
}

/// For each reason asked, every place named for it on the day, with everything that holds it. None is chosen over another: a business
/// incorporated in two places gets both. A reason asked for and not named is an error. With no reasons asked, every reason named.
pub fn applicable<'a>(
    register: &'a JurisdictionRegistry,
    context: &'a JurisdictionContext,
    reasons: &[ContextKind],
    query: TemporalQuery,
    budget: &mut WorkBudget,
) -> Result<Vec<PlaceOnDay<'a>>, JurisdictionError> {
    let entries: Vec<&ContextEntry> = if reasons.is_empty() {
        context.on(query.day()).collect()
    } else {
        let mut all = Vec::new();
        for &reason in reasons {
            all.extend(context.places(reason, query.day())?);
        }
        all
    };
    let mut answer = Vec::new();
    for entry in entries {
        let definition = register.in_effect(&entry.place, query)?;
        let last_known = match definition {
            Some(_) => None,
            None => register.latest_known(&entry.place, query)?,
        };
        let (held_by, overlaps) = match definition {
            Some(_) => (
                holders(register.relationships(), &entry.place, query, budget)?,
                overlapping(register.relationships(), &entry.place, query),
            ),
            None => (Vec::new(), Vec::new()),
        };
        let mut authorities = register.authorities_of(&entry.place, None, query);
        for holding in &held_by {
            authorities.extend(register.authorities_of(holding.holder, None, query));
        }
        answer.push(PlaceOnDay {
            entry,
            definition,
            last_known,
            claims: register.claims_about(&entry.place, query),
            authorities,
            holders: held_by,
            overlaps,
        });
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use vimbai_common::validation::WorkCost;

    use super::*;
    use crate::countries::place_of_code;
    use crate::registry::bundled;
    use crate::temporal::EffectivePeriod;
    use crate::tests::day;

    #[test]
    fn a_business_in_rhodesia_and_then_zimbabwe_is_shown_each_on_its_own_days() {
        let independence = Some(day("1980-04-18"));
        let context = JurisdictionContext::new()
            .with(ContextEntry {
                kind: ContextKind::Incorporation,
                place: place_of_code("RH").expect("a place"),
                period: EffectivePeriod::new(None, independence).expect("a period"),
            })
            .and_then(|one| {
                one.with(ContextEntry {
                    kind: ContextKind::Incorporation,
                    place: place_of_code("ZW")?,
                    period: EffectivePeriod::new(independence, None)?,
                })
            })
            .and_then(|one| {
                one.with(ContextEntry {
                    kind: ContextKind::Operations,
                    place: place_of_code("ZA")?,
                    period: EffectivePeriod::ALWAYS,
                })
            })
            .expect("a context");
        let mut budget = WorkBudget::new(WorkCost::work(100_000));
        let on = |text: &str| TemporalQuery::on(day(text));
        let names = |found: Vec<PlaceOnDay<'_>>, text: &str| -> Vec<String> {
            found
                .iter()
                .map(|one| {
                    let name = one
                        .definition
                        .and_then(|definition| definition.name_on(day(text), "en"));
                    format!("{} {}", one.entry.kind, name.unwrap_or("-"))
                })
                .collect()
        };
        let then = applicable(
            bundled(),
            &context,
            &[ContextKind::Incorporation],
            on("1975-01-01"),
            &mut budget,
        )
        .expect("places");
        assert_eq!(
            names(then, "1975-01-01"),
            ["incorporation Southern Rhodesia"]
        );
        let now =
            applicable(bundled(), &context, &[], on("2026-12-28"), &mut budget).expect("places");
        assert_eq!(
            names(now, "2026-12-28"),
            ["incorporation Zimbabwe", "operations South Africa"]
        );
        assert!(matches!(
            applicable(
                bundled(),
                &context,
                &[ContextKind::TaxResidency],
                on("2026-12-28"),
                &mut budget
            ),
            Err(JurisdictionError::MissingContext(_))
        ));
    }
}
