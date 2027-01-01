//! A restatement keeps the figure it replaces as it was reported: its value, the day it was for and the point in the record it was
//! reported at. The new figure sits beside it; the old one is never rewritten.

use vimbai_common::temporal::CivilDate;
use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reported {
    pub value: Money,
    pub for_day: CivilDate,
    pub known_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restated {
    pub previously: Reported,
    pub now: Money,
    pub known_at: u64,
}

impl Restated {
    pub fn change(&self) -> Money {
        self.now.minus(&self.previously.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restatement_keeps_the_old_figure_and_its_point_in_the_record() {
        let m = |text: &str| Money::parse(text).unwrap();
        let old = Reported {
            value: m("100"),
            for_day: CivilDate::new(2026, 12, 31).unwrap(),
            known_at: 40,
        };
        let new = Restated {
            previously: old.clone(),
            now: m("90"),
            known_at: 55,
        };
        assert_eq!(new.previously, old);
        assert_eq!(new.change(), m("-10"));
    }
}
