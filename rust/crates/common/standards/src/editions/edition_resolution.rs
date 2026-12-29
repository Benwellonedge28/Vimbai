//! Which edition of a standard applies to a period.

use vimbai_common::temporal::CivilDate;

use crate::editions::StandardEdition;
use crate::identity::StandardId;
use crate::StandardsError;

/// The edition that applies to a period, and the later editions already published that do not apply yet. A later edition is shown so
/// a reader knows it is coming; it is never used before its day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditionChoice<'a> {
    pub edition: &'a StandardEdition,
    pub published_not_yet_applicable: Vec<&'a StandardEdition>,
}

/// The latest edition of `standard` that applies to a period beginning on `period_start`, among those published by `known_on`. An
/// edition published but not yet applicable is not chosen; none applying is an error, not the first edition to hand.
pub fn edition_for<'a>(
    standard: &StandardId,
    editions: &'a [StandardEdition],
    period_start: CivilDate,
    known_on: CivilDate,
) -> Result<EditionChoice<'a>, StandardsError> {
    let known: Vec<&StandardEdition> = editions
        .iter()
        .filter(|one| {
            one.id.standard() == standard && one.published.is_none_or(|day| day <= known_on)
        })
        .collect();
    let edition = known
        .iter()
        .filter(|one| one.applies_from <= period_start)
        .max_by_key(|one| one.applies_from)
        .copied()
        .ok_or_else(|| {
            StandardsError::NotApplicable(format!(
                "no edition of {standard} applies to a period that begins on {period_start}"
            ))
        })?;
    let mut later: Vec<&StandardEdition> = known
        .into_iter()
        .filter(|one| one.applies_from > period_start)
        .collect();
    later.sort_by_key(|one| one.applies_from);
    Ok(EditionChoice {
        edition,
        published_not_yet_applicable: later,
    })
}
