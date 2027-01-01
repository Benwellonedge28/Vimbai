//! The day an entry counts in its period is its effective day: not the day it was asked for, recorded or synchronised.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryTimes {
    pub effective: CivilDate,
    pub requested_at: String,
    pub recorded_at: String,
    pub synchronised_at: Option<String>,
}

pub fn counting_day(times: &EntryTimes) -> CivilDate {
    times.effective
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_december_entry_synchronised_in_january_counts_in_december() {
        let times = EntryTimes {
            effective: CivilDate::new(2026, 12, 31).unwrap(),
            requested_at: "2026-12-31T22:00:00Z".into(),
            recorded_at: "2027-01-02T08:00:00Z".into(),
            synchronised_at: Some("2027-01-02T08:00:00Z".into()),
        };
        assert_eq!(counting_day(&times), CivilDate::new(2026, 12, 31).unwrap());
    }
}
