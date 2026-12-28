//! The day a question is about.

use vimbai_common::temporal::CivilDate;

use super::{EffectivePeriod, KnownPeriod};

/// A day on which something is to be in effect, and, when it matters, the day whose knowledge is to be used. Without that second day
/// the register answers with all it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemporalQuery {
    on: CivilDate,
    as_known_on: Option<CivilDate>,
}

impl TemporalQuery {
    pub fn on(day: CivilDate) -> Self {
        Self {
            on: day,
            as_known_on: None,
        }
    }

    #[must_use]
    pub fn as_known_on(mut self, day: CivilDate) -> Self {
        self.as_known_on = Some(day);
        self
    }

    pub fn day(self) -> CivilDate {
        self.on
    }

    pub fn known_day(self) -> Option<CivilDate> {
        self.as_known_on
    }

    /// Whether something with these two periods answers this question.
    pub fn sees(self, effective: EffectivePeriod, known: KnownPeriod) -> bool {
        effective.includes(self.on) && self.knows(known)
    }

    /// Whether a revision was known on the day of knowledge asked, or is known now when none was asked.
    pub fn knows(self, known: KnownPeriod) -> bool {
        match self.as_known_on {
            Some(day) => known.known_on(day),
            None => known.replaced().is_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn a_change_is_neither_known_before_it_is_recorded_nor_in_effect_before_its_day() {
        // published and recorded on 1 March, in effect from 1 April
        let effective = EffectivePeriod::new(Some(day("2026-04-01")), None).expect("a period");
        let known = KnownPeriod::new(Some(day("2026-03-01")), None).expect("a period");
        let question = |on: &str| TemporalQuery::on(day(on));
        assert!(!question("2026-04-02")
            .as_known_on(day("2026-02-28"))
            .sees(effective, known));
        assert!(
            !question("2026-03-20").sees(effective, known),
            "known, but not yet in effect"
        );
        assert!(question("2026-04-02").sees(effective, known));
        assert!(question("2026-04-02")
            .as_known_on(day("2026-03-01"))
            .sees(effective, known));

        let replaced =
            KnownPeriod::new(Some(day("2026-03-01")), Some(day("2026-05-01"))).expect("a period");
        assert!(
            !question("2026-04-02").sees(effective, replaced),
            "a revision that was replaced is not what is known now"
        );
        assert!(question("2026-04-02")
            .as_known_on(day("2026-04-30"))
            .sees(effective, replaced));
    }
}
