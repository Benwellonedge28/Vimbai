//! A record with both its times: the span of days it holds for, the span of history in which it was the known version, its revision and
//! where it came from. Both times are kept; neither is derived from the other.

use crate::temporal::revision_interval::Known;
use crate::temporal::valid_interval::ValidInterval;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitemporal<T> {
    pub id: String,
    pub valid: ValidInterval,
    pub known: Known,
    pub revision: u32,
    pub provenance: String,
    pub value: T,
}

impl<T> Bitemporal<T> {
    pub fn applies(&self, day: vimbai_common::temporal::CivilDate, position: u64) -> bool {
        self.valid.holds(day) && self.known.known_at(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::temporal::CivilDate;

    #[test]
    fn a_rate_holds_only_for_its_days_and_only_while_it_was_the_known_version() {
        let day = |d| CivilDate::new(2027, 1, d).unwrap();
        let rate = Bitemporal {
            id: "rate-1".into(),
            valid: ValidInterval::new("gregorian", day(1), Some(day(10))).unwrap(),
            known: Known {
                from: 5,
                until: Some(9),
            },
            revision: 1,
            provenance: "central bank".into(),
            value: "1.2",
        };
        assert!(rate.applies(day(3), 6));
        assert!(!rate.applies(day(12), 6));
        assert!(!rate.applies(day(3), 9));
    }
}
