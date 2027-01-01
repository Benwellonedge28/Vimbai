//! An approval is of one revision of a record, at the time it was given. Approving does not move the day the record takes effect.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub record: String,
    pub revision: u32,
    pub approved_at: String,
}

/// Whether the approval covers this revision; an approval of an earlier revision does not cover a later one.
pub fn covers(approval: &Approval, record: &str, revision: u32) -> bool {
    approval.record == record && approval.revision == revision
}

/// The effective day is the record's own; an approval never supplies it.
pub fn effective_day(record_day: CivilDate, _approval: &Approval) -> CivilDate {
    record_day
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approval_covers_only_the_revision_it_approved_and_not_the_effective_day() {
        let approval = Approval {
            record: "bill-1".into(),
            revision: 2,
            approved_at: "2027-02-03T09:00:00Z".into(),
        };
        assert!(covers(&approval, "bill-1", 2));
        assert!(!covers(&approval, "bill-1", 3));
        let day = CivilDate::new(2027, 1, 31).unwrap();
        assert_eq!(effective_day(day, &approval), day);
    }
}
