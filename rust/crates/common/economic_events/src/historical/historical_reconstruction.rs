//! The events recorded by a day, with the corrections recorded by then in place of what they correct.

use vimbai_common::temporal::CivilDate;

use crate::foundation::EconomicEvent;

/// Every event recorded on or before `cutoff` that no correction recorded by then replaces. A correction recorded later is not seen,
/// so an earlier day reads as it was read then. A correction of a correction replaces both.
pub fn as_known(events: &[EconomicEvent], cutoff: CivilDate) -> Vec<&EconomicEvent> {
    let seen: Vec<&EconomicEvent> = events
        .iter()
        .filter(|one| one.known.recorded_on <= cutoff)
        .collect();
    seen.iter()
        .copied()
        .filter(|one| {
            !seen
                .iter()
                .any(|other| other.corrects.as_ref() == Some(&one.id))
        })
        .collect()
}
