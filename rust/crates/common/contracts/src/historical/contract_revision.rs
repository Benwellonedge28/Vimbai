//! A revision of the terms, from the day it applies, recorded on the day it became known.

use vimbai_common::temporal::CivilDate;

use crate::identity::ContractRevisionId;
use crate::terms::SaleTerms;
use crate::ContractError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractRevision {
    pub id: ContractRevisionId,
    /// The first day these terms govern.
    pub effective_from: CivilDate,
    /// The day this revision was written down. A reader on an earlier day never sees it.
    pub recorded_on: CivilDate,
    pub terms: SaleTerms,
}

/// The terms that govern a day, as known on another: the latest revision written down by then that applies from that day or before.
/// A later amendment for a future period leaves earlier days as they were, and one written down after `known_on` is not seen.
pub fn terms_on(
    revisions: &[ContractRevision],
    day: CivilDate,
    known_on: CivilDate,
) -> Result<&ContractRevision, ContractError> {
    revisions
        .iter()
        .filter(|one| one.recorded_on <= known_on && one.effective_from <= day)
        .max_by_key(|one| (one.effective_from, one.id.revision()))
        .ok_or_else(|| {
            ContractError::NotInEffect(format!("no terms govern {day} as known on {known_on}"))
        })
}
