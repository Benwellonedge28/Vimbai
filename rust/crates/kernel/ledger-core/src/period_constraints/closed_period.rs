//! A closed period takes no ordinary entry. The refusal says what would be needed, an adjustment or a reopening, and the entry's date is
//! never moved to the next open period to get it through.

use vimbai_common::temporal::CivilDate;

use crate::period_constraints::period_snapshot::{PeriodSnapshot, PeriodState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosedAnswer {
    Allowed,
    /// Closed: post it as an adjustment if the Book allows one, or have the period reopened. The date stays as given.
    NeedsAdjustmentOrReopening {
        period: String,
        day: CivilDate,
    },
}

pub fn answer(snapshot: &PeriodSnapshot, day: CivilDate) -> ClosedAnswer {
    if snapshot.state == PeriodState::Closed && snapshot.period.holds(day) {
        ClosedAnswer::NeedsAdjustmentOrReopening {
            period: snapshot.period.name.clone(),
            day,
        }
    } else {
        ClosedAnswer::Allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::period_constraints::period_snapshot::fixture::january;

    #[test]
    fn an_entry_into_a_closed_month_keeps_its_date_and_is_told_what_it_needs() {
        let day = CivilDate::new(2027, 1, 20).unwrap();
        assert_eq!(
            answer(&january(PeriodState::Closed), day),
            ClosedAnswer::NeedsAdjustmentOrReopening {
                period: "2027-01".into(),
                day
            }
        );
        assert_eq!(
            answer(&january(PeriodState::Open), day),
            ClosedAnswer::Allowed
        );
    }
}
